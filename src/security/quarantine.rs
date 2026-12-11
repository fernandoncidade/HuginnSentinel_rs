// SPDX-License-Identifier: AGPL-3.0-only

use rusqlite::{Connection, params};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::services::metadados::calcular_sha256;
use crate::utils::paths::obter_caminho_persistente;

const CRITICAL_SYSTEM_FILENAMES: &[&str] = &[
    "pagefile.sys",
    "hiberfil.sys",
    "swapfile.sys",
    "bootmgr",
    "bootnxt",
    "ntldr",
    "ntoskrnl.exe",
    "hal.dll",
    "winload.exe",
    "winload.efi",
    "lsass.exe",
    "csrss.exe",
    "smss.exe",
    "wininit.exe",
    "services.exe",
    "explorer.exe",
    "ntuser.dat",
    "usrclass.dat",
];

const ALWAYS_LOCKED_DB_EXTS: &[&str] = &[
    "db-wal",
    "db-shm",
    "db-journal",
    "ldf",
    "edb",
    "ost",
    "pst",
    "vhd",
    "vhdx",
    "vmdk",
];

const ACTIVE_DB_EXTS: &[&str] = &["db", "sqlite", "sqlite3", "mdf", "ndf", "ibd"];

/// Erros tipados da quarentena com travas operacionais e validação de integridade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuarantineError {
    FileNotFound(String),
    NotRegularFile(String),
    ProtectedSystemPath(String),
    ProtectedAppPath(String),
    DatabaseOrFileInUse(String),
    ConfirmationRequired,
    IoFailure(String),
    DatabaseFailure(String),
    IntegrityMismatch { expected: String, actual: String },
}

impl fmt::Display for QuarantineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileNotFound(p) => write!(f, "Arquivo não encontrado para quarentena: {}", p),
            Self::NotRegularFile(p) => {
                write!(f, "O caminho selecionado não é um arquivo regular: {}", p)
            }
            Self::ProtectedSystemPath(p) => write!(
                f,
                "Operação bloqueada: caminho ou arquivo crítico do sistema operacional protegido ({})",
                p
            ),
            Self::ProtectedAppPath(p) => write!(
                f,
                "Operação bloqueada: arquivo interno do Huginn Sentinel ou item já em quarentena ({})",
                p
            ),
            Self::DatabaseOrFileInUse(p) => write!(
                f,
                "Operação bloqueada: banco de dados ativo ou arquivo bloqueado em uso por outro processo ({})",
                p
            ),
            Self::ConfirmationRequired => {
                write!(
                    f,
                    "Confirmação dupla explícita obrigatória antes de isolar o arquivo."
                )
            }
            Self::IoFailure(msg) => write!(f, "Falha de E/S durante quarentena: {}", msg),
            Self::DatabaseFailure(msg) => {
                write!(f, "Falha ao registrar quarentena no banco SQLite: {}", msg)
            }
            Self::IntegrityMismatch { expected, actual } => write!(
                f,
                "Divergência de integridade SHA-256! Esperado: {}, Atual: {}",
                expected, actual
            ),
        }
    }
}

impl std::error::Error for QuarantineError {}

fn normalize_win_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    stripped
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn is_within_dir(candidate_norm: &str, dir_norm: &str) -> bool {
    if dir_norm.is_empty() {
        return false;
    }
    candidate_norm == dir_norm
        || candidate_norm
            .strip_prefix(dir_norm)
            .is_some_and(|rest| rest.starts_with('\\'))
}

fn collect_protected_system_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    for var in ["SystemRoot", "windir"] {
        if let Ok(val) = std::env::var(var) {
            let norm = normalize_win_path(Path::new(&val));
            if !norm.is_empty() {
                dirs.push(norm);
            }
        }
    }
    for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        if let Ok(val) = std::env::var(var) {
            let norm = normalize_win_path(Path::new(&val));
            if !norm.is_empty() {
                dirs.push(norm);
            }
        }
    }
    if let Ok(val) = std::env::var("ProgramData") {
        let pd = PathBuf::from(val).join("Microsoft");
        let norm = normalize_win_path(&pd);
        if !norm.is_empty() {
            dirs.push(norm);
        }
    }
    for fallback in [
        r"c:\windows",
        r"c:\program files",
        r"c:\program files (x86)",
        r"c:\recovery",
        r"c:\boot",
    ] {
        dirs.push(fallback.to_string());
    }
    dirs.sort();
    dirs.dedup();
    dirs
}

fn has_active_db_sidecar(caminho: &Path) -> bool {
    let raw = caminho.to_string_lossy();
    for suffix in ["-wal", "-shm", "-journal", "-lock"] {
        let sidecar = PathBuf::from(format!("{}{}", raw, suffix));
        if sidecar.exists() {
            return true;
        }
    }
    false
}

fn check_exclusive_file_access(caminho: &Path) -> Result<(), QuarantineError> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let res = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(caminho);
        if let Err(e) = res {
            let raw_code = e.raw_os_error();
            if matches!(raw_code, Some(32) | Some(33))
                || e.kind() == std::io::ErrorKind::PermissionDenied
            {
                return Err(QuarantineError::DatabaseOrFileInUse(
                    caminho.display().to_string(),
                ));
            }
        }
    }
    #[cfg(not(windows))]
    let _ = caminho;

    Ok(())
}

/// Valida um caminho contra as travas de proteção do sistema operacional, arquivos internos e arquivos em uso.
pub fn validar_caminho_para_quarentena(caminho: &Path) -> Result<(), QuarantineError> {
    let display = caminho.display().to_string();
    let meta = fs::symlink_metadata(caminho).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            QuarantineError::FileNotFound(display.clone())
        } else {
            QuarantineError::IoFailure(format!("{}: {}", display, e))
        }
    })?;

    if !meta.is_file() {
        return Err(QuarantineError::NotRegularFile(display));
    }

    let norm = normalize_win_path(caminho);
    let file_name_lower = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    // 1. Bloqueio de pastas críticas do Windows e partições de recuperação/boot
    for sys_dir in collect_protected_system_dirs() {
        if is_within_dir(&norm, &sys_dir) {
            return Err(QuarantineError::ProtectedSystemPath(display));
        }
    }
    for marker in [
        "\\system volume information\\",
        "\\$recycle.bin\\",
        "\\recovery\\",
        "\\efi\\microsoft\\",
    ] {
        if norm.contains(marker) {
            return Err(QuarantineError::ProtectedSystemPath(display));
        }
    }
    if CRITICAL_SYSTEM_FILENAMES.contains(&file_name_lower.as_str()) {
        return Err(QuarantineError::ProtectedSystemPath(display));
    }

    // 2. Bloqueio de arquivos do próprio aplicativo e itens já isolados
    if file_name_lower == "huginnsentinel.exe"
        || file_name_lower == "huginnsentinel-cli.exe"
        || file_name_lower.ends_with(".quar")
    {
        return Err(QuarantineError::ProtectedAppPath(display));
    }
    if let Ok(cur_exe) = std::env::current_exe()
        && normalize_win_path(&cur_exe) == norm
    {
        return Err(QuarantineError::ProtectedAppPath(display));
    }
    let persistent_norm = normalize_win_path(&obter_caminho_persistente());
    if is_within_dir(&norm, &persistent_norm) {
        return Err(QuarantineError::ProtectedAppPath(display));
    }

    // 3. Bloqueio de bancos de dados ativos e arquivos em uso por outros processos
    let ext_owned = if file_name_lower.ends_with(".db-wal") {
        "db-wal".to_string()
    } else if file_name_lower.ends_with(".db-shm") {
        "db-shm".to_string()
    } else if file_name_lower.ends_with(".db-journal") {
        "db-journal".to_string()
    } else {
        caminho
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default()
    };

    if ALWAYS_LOCKED_DB_EXTS.contains(&ext_owned.as_str())
        || (ACTIVE_DB_EXTS.contains(&ext_owned.as_str()) && has_active_db_sidecar(caminho))
    {
        return Err(QuarantineError::DatabaseOrFileInUse(display));
    }

    check_exclusive_file_access(caminho)?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct QuarantinedItem {
    pub id: i64,
    pub caminho_original: String,
    pub caminho_quarentena: String,
    pub hash_sha256: String,
    pub tamanho_bytes: u64,
    pub data_quarentena: String,
    pub motivo: String,
    pub status: String,
    pub evidence_id: String,
}

pub struct Quarentena {
    db_path: PathBuf,
    quarantine_dir: PathBuf,
}

impl Quarentena {
    pub fn new(db_path: PathBuf) -> Self {
        let quarantine_dir = obter_caminho_persistente().join("quarantine");
        Self::new_with_dir(db_path, quarantine_dir)
    }

    /// Construtor com diretório de quarentena explícito (ideal para testes isolados).
    pub fn new_with_dir(db_path: PathBuf, quarantine_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&quarantine_dir);
        let s = Self {
            db_path,
            quarantine_dir,
        };
        let _ = s.inicializar_tabela();
        s
    }

    fn inicializar_tabela(&self) -> Result<(), rusqlite::Error> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS quarentena (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                caminho_original TEXT,
                caminho_quarentena TEXT,
                hash_sha256 TEXT,
                tamanho_bytes INTEGER,
                data_quarentena TEXT,
                motivo TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_quar_original ON quarentena (caminho_original);",
        )?;
        Ok(())
    }

    /// Valida o arquivo alvo antes de iniciar ou confirmar o isolamento em quarentena.
    pub fn validar_isolamento(&self, caminho: &Path) -> Result<(), QuarantineError> {
        let norm = normalize_win_path(caminho);
        let display = caminho.display().to_string();

        let quar_dir_norm = normalize_win_path(&self.quarantine_dir);
        if is_within_dir(&norm, &quar_dir_norm) {
            return Err(QuarantineError::ProtectedAppPath(display));
        }
        let db_norm = normalize_win_path(&self.db_path);
        if norm == db_norm
            || norm == format!("{}-wal", db_norm)
            || norm == format!("{}-shm", db_norm)
        {
            return Err(QuarantineError::ProtectedAppPath(display));
        }

        validar_caminho_para_quarentena(caminho)
    }

    fn gerar_destino_unico(&self, file_name: &str) -> PathBuf {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S_%3f").to_string();
        let base_cand = self
            .quarantine_dir
            .join(format!("{}_{}.quar", file_name, timestamp));
        if !base_cand.exists() {
            return base_cand;
        }
        for idx in 1..1000 {
            let cand = self
                .quarantine_dir
                .join(format!("{}_{}_{}.quar", file_name, timestamp, idx));
            if !cand.exists() {
                return cand;
            }
        }
        base_cand
    }

    /// Isola um arquivo com verificação de travas de proteção, confirmação dupla explícita,
    /// conferência pós-cópia SHA-256 e rollback automático em caso de falha no banco.
    pub fn isolar_arquivo_confirmado(
        &self,
        caminho: &Path,
        motivo: &str,
        confirmacao_dupla: bool,
    ) -> Result<QuarantinedItem, QuarantineError> {
        if !confirmacao_dupla {
            return Err(QuarantineError::ConfirmationRequired);
        }

        self.validar_isolamento(caminho)?;

        let hash = calcular_sha256(caminho).unwrap_or_default();
        let tamanho = caminho.metadata().map(|m| m.len()).unwrap_or(0);
        let file_name = caminho
            .file_name()
            .ok_or_else(|| QuarantineError::NotRegularFile(caminho.display().to_string()))?
            .to_string_lossy()
            .to_string();

        let _ = fs::create_dir_all(&self.quarantine_dir);
        let dest_path = self.gerar_destino_unico(&file_name);

        if fs::rename(caminho, &dest_path).is_err() {
            fs::copy(caminho, &dest_path).map_err(|e| {
                QuarantineError::IoFailure(format!(
                    "Falha ao copiar arquivo para quarentena: {}",
                    e
                ))
            })?;

            let dest_hash = calcular_sha256(&dest_path).unwrap_or_default();
            if !hash.is_empty() && dest_hash != hash {
                let _ = fs::remove_file(&dest_path);
                return Err(QuarantineError::IntegrityMismatch {
                    expected: hash,
                    actual: dest_hash,
                });
            }

            if let Err(e) = fs::remove_file(caminho) {
                let _ = fs::remove_file(&dest_path);
                return Err(QuarantineError::IoFailure(format!(
                    "Falha ao remover arquivo original após cópia verificada: {}",
                    e
                )));
            }
        }

        let original_str = caminho.to_string_lossy().to_string();
        let quar_str = dest_path.to_string_lossy().to_string();
        let data_str = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let conn = match Connection::open(&self.db_path) {
            Ok(c) => c,
            Err(e) => {
                let _ = fs::rename(&dest_path, caminho).or_else(|_| {
                    fs::copy(&dest_path, caminho).and_then(|_| fs::remove_file(&dest_path))
                });
                return Err(QuarantineError::DatabaseFailure(e.to_string()));
            }
        };

        if let Err(e) = conn.execute(
            "INSERT INTO quarentena (caminho_original, caminho_quarentena, hash_sha256, tamanho_bytes, data_quarentena, motivo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![original_str, quar_str, hash, tamanho as i64, data_str, motivo],
        ) {
            let _ = fs::rename(&dest_path, caminho).or_else(|_| {
                fs::copy(&dest_path, caminho).and_then(|_| fs::remove_file(&dest_path))
            });
            return Err(QuarantineError::DatabaseFailure(e.to_string()));
        }

        let id = conn.last_insert_rowid();

        Ok(QuarantinedItem {
            id,
            caminho_original: original_str,
            caminho_quarentena: quar_str,
            hash_sha256: hash,
            tamanho_bytes: tamanho,
            data_quarentena: data_str,
            motivo: motivo.to_string(),
            status: "Capturado".to_string(),
            evidence_id: format!("EV-QUAR-{:04}", id),
        })
    }

    pub fn isolar_arquivo(&self, caminho: &Path, motivo: &str) -> Option<QuarantinedItem> {
        self.isolar_arquivo_confirmado(caminho, motivo, true).ok()
    }

    pub fn listar(&self) -> Vec<QuarantinedItem> {
        let Ok(conn) = Connection::open(&self.db_path) else {
            return Vec::new();
        };

        let mut stmt = match conn.prepare("SELECT id, caminho_original, caminho_quarentena, hash_sha256, tamanho_bytes, data_quarentena, motivo FROM quarentena ORDER BY id DESC") {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            Ok(QuarantinedItem {
                id,
                caminho_original: row.get(1)?,
                caminho_quarentena: row.get(2)?,
                hash_sha256: row.get(3)?,
                tamanho_bytes: row.get::<_, i64>(4)? as u64,
                data_quarentena: row.get(5)?,
                motivo: row.get(6)?,
                status: "Capturado".to_string(),
                evidence_id: format!("EV-QUAR-{:04}", id),
            })
        });

        match rows {
            Ok(it) => it.filter_map(Result::ok).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn restaurar(&self, id: i64, destino_personalizado: Option<&Path>) -> Result<(), String> {
        let Ok(conn) = Connection::open(&self.db_path) else {
            return Err("Falha ao abrir banco de quarentena".to_string());
        };

        let item: Option<(String, String, String)> = conn
            .query_row(
                "SELECT caminho_original, caminho_quarentena, hash_sha256 FROM quarentena WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .ok();

        let Some((orig_str, quar_str, hash_esperado)) = item else {
            return Err("Registro de quarentena não encontrado".to_string());
        };

        let quar_path = Path::new(&quar_str);
        if !quar_path.exists() {
            return Err(format!("Arquivo de quarentena ausente: {}", quar_str));
        }

        // Validação estrita de integridade via SHA-256 antes da restauração
        let hash_atual = calcular_sha256(quar_path).unwrap_or_default();
        if !hash_esperado.is_empty() && hash_atual != hash_esperado {
            return Err(format!(
                "Falha de integridade criptográfica SHA-256! Esperado: {}, Atual: {}",
                hash_esperado, hash_atual
            ));
        }

        let destino = if let Some(dest) = destino_personalizado {
            dest.to_path_buf()
        } else {
            PathBuf::from(orig_str)
        };

        if let Some(parent) = destino.parent() {
            let _ = fs::create_dir_all(parent);
        }

        if fs::copy(quar_path, &destino).is_err() {
            return Err(format!("Falha ao copiar para destino: {:?}", destino));
        }

        let _ = fs::remove_file(quar_path);
        let _ = conn.execute("DELETE FROM quarentena WHERE id = ?1", params![id]);

        Ok(())
    }
}
