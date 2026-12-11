// SPDX-License-Identifier: AGPL-3.0-only

use huginn_rs::core::event::EventModel;
use huginn_rs::core::types::OperationType;
use huginn_rs::security::{
    BaselineCriptografico, BaselineStatus, DiffConteudo, MotorRegras, QuarantineError, Quarentena,
    ScoreRisco, validar_caminho_para_quarentena,
};
use std::fs;
use std::path::Path;

#[test]
fn test_rules_threat_detection() {
    let ev_ransom = EventModel::new(
        OperationType::Adicionado,
        "relatorio.pdf.locked",
        "C:\\Users\\Public",
    );
    let matches_ransom = MotorRegras::avaliar(&ev_ransom);
    assert!(
        !matches_ransom.is_empty(),
        "Deveria detectar extensão de ransomware .locked"
    );
    assert!(matches_ransom.iter().any(|m| m.rule_id == "SEC-R01"));

    let mut ev_double_ext = EventModel::new(
        OperationType::Adicionado,
        "fatura.pdf.exe",
        "C:\\Users\\Downloads",
    );
    ev_double_ext.tipo = "exe".to_string();
    let matches_double = MotorRegras::avaliar(&ev_double_ext);
    assert!(matches_double.iter().any(|m| m.rule_id == "SEC-R02"));

    ScoreRisco::avaliar_evento(&mut ev_double_ext);
    assert!(
        ev_double_ext.risk_score >= 60,
        "Risco de extensão dupla executável deve ser alto ou crítico"
    );
    assert!(!ev_double_ext.alerta_resumo.is_empty());
}

#[test]
fn test_diff_conteudo_formatting() {
    let diff_plus = DiffConteudo::resumir_diferenca(1024.0, 2048.0);
    assert_eq!(diff_plus, "+1024 bytes");

    let diff_minus = DiffConteudo::resumir_diferenca(2048.0, 1024.0);
    assert_eq!(diff_minus, "-1024 bytes");

    let diff_zero = DiffConteudo::resumir_diferenca(100.0, 100.0);
    assert_eq!(diff_zero, "Sem variação de tamanho");
}

#[test]
fn test_baseline_criptografico() {
    let temp_dir = std::env::temp_dir().join(format!(
        "linceu_test_base_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::create_dir_all(&temp_dir).unwrap();

    let test_file = temp_dir.join("arquivo_alvo.txt");
    fs::write(&test_file, "CONTEUDO_ORIGINAL_INTEGRO").unwrap();

    let db_path = temp_dir.join("baseline.db");
    let baseline = BaselineCriptografico::new(db_path);

    // Primeiro registro no baseline
    let (status1, _) = baseline.verificar_e_atualizar(&test_file, true);
    assert_eq!(status1, BaselineStatus::Novo);

    // Verificação sem modificação
    let (status2, _) = baseline.verificar_e_atualizar(&test_file, false);
    assert_eq!(status2, BaselineStatus::Integral);

    // Modificação no conteúdo do arquivo
    fs::write(&test_file, "CONTEUDO_ADULTERADO").unwrap();
    let (status3, _) = baseline.verificar_e_atualizar(&test_file, false);
    assert_eq!(status3, BaselineStatus::Modificado);

    let _ = fs::remove_dir_all(temp_dir);
}

#[test]
fn test_quarentena_isolamento_e_restauracao() {
    let temp_dir = std::env::temp_dir().join(format!(
        "linceu_test_quar_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::create_dir_all(&temp_dir).unwrap();

    let arquivo_teste = temp_dir.join("arquivo_suspeito.txt");
    fs::write(&arquivo_teste, "CONTEUDO_SUSPEITO_PARA_ISOLAMENTO").unwrap();

    let db_path = temp_dir.join("quarentena.db");
    let quarentena = Quarentena::new(db_path);

    let item = quarentena
        .isolar_arquivo(&arquivo_teste, "Teste de ameaça heurística")
        .expect("Falha ao isolar arquivo");
    assert!(
        !arquivo_teste.exists(),
        "Arquivo original deve ter sido removido ao ser isolado"
    );
    assert!(
        Path::new(&item.caminho_quarentena).exists(),
        "Arquivo deve estar presente no cofre da quarentena"
    );

    // Restauração com validação de hash SHA-256
    quarentena
        .restaurar(item.id, None)
        .expect("Falha ao restaurar arquivo da quarentena");
    assert!(
        arquivo_teste.exists(),
        "Arquivo deve existir novamente no local de origem"
    );
    assert_eq!(
        fs::read_to_string(&arquivo_teste).unwrap(),
        "CONTEUDO_SUSPEITO_PARA_ISOLAMENTO"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_quarentena_bloqueia_pastas_criticas_windows() {
    let temp_dir = std::env::temp_dir().join(format!(
        "huginn_test_quar_sys_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::create_dir_all(&temp_dir).unwrap();

    let critical_file = temp_dir.join("pagefile.sys");
    fs::write(&critical_file, "swap").unwrap();
    let res_crit = validar_caminho_para_quarentena(&critical_file);
    assert!(
        matches!(res_crit, Err(QuarantineError::ProtectedSystemPath(_))),
        "pagefile.sys deve ser bloqueado pela trava de sistema: {:?}",
        res_crit
    );

    let win_notepad = Path::new(r"C:\Windows\System32\notepad.exe");
    if win_notepad.exists() {
        let res_win = validar_caminho_para_quarentena(win_notepad);
        assert!(
            matches!(res_win, Err(QuarantineError::ProtectedSystemPath(_))),
            "C:\\Windows\\System32 deve ser bloqueado: {:?}",
            res_win
        );
    }

    let app_bin = temp_dir.join("huginnsentinel.exe");
    fs::write(&app_bin, "bin").unwrap();
    let res_app = validar_caminho_para_quarentena(&app_bin);
    assert!(
        matches!(res_app, Err(QuarantineError::ProtectedAppPath(_))),
        "Binário próprio huginnsentinel.exe deve ser protegido: {:?}",
        res_app
    );

    let already_quar = temp_dir.join("amostra.quar");
    fs::write(&already_quar, "quar").unwrap();
    let res_quar = validar_caminho_para_quarentena(&already_quar);
    assert!(
        matches!(res_quar, Err(QuarantineError::ProtectedAppPath(_))),
        "Itens com extensão .quar não devem ser isolados recursivamente: {:?}",
        res_quar
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_quarentena_bloqueia_arquivo_em_uso_e_sqlite_ativo() {
    let temp_dir = std::env::temp_dir().join(format!(
        "huginn_test_quar_inuse_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let quar_dir = temp_dir.join("quarantine");
    fs::create_dir_all(&temp_dir).unwrap();

    let quarentena = Quarentena::new_with_dir(temp_dir.join("sec.db"), quar_dir.clone());

    let active_db = temp_dir.join("app_ativo.db");
    let active_wal = temp_dir.join("app_ativo.db-wal");
    fs::write(&active_db, "SQLite format 3\0").unwrap();
    fs::write(&active_wal, "wal-active").unwrap();

    let res_db = quarentena.validar_isolamento(&active_db);
    assert!(
        matches!(res_db, Err(QuarantineError::DatabaseOrFileInUse(_))),
        "Banco de dados com sidecar -wal deve ser bloqueado: {:?}",
        res_db
    );
    let res_wal = quarentena.validar_isolamento(&active_wal);
    assert!(
        matches!(res_wal, Err(QuarantineError::DatabaseOrFileInUse(_))),
        "Arquivo .db-wal deve ser bloqueado: {:?}",
        res_wal
    );

    // Arquivo interno do próprio banco de quarentena também deve ser bloqueado
    let res_self_db = quarentena.validar_isolamento(&temp_dir.join("sec.db"));
    assert!(
        matches!(res_self_db, Err(QuarantineError::ProtectedAppPath(_))),
        "Banco próprio de quarentena deve ser bloqueado: {:?}",
        res_self_db
    );

    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let locked_file = temp_dir.join("em_uso.log");
        fs::write(&locked_file, "registro ativo").unwrap();
        let _guard = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&locked_file)
            .expect("Falha ao abrir arquivo com trava exclusiva para teste");

        let res_locked = quarentena.validar_isolamento(&locked_file);
        assert!(
            matches!(res_locked, Err(QuarantineError::DatabaseOrFileInUse(_))),
            "Arquivo travado em uso exclusivo no Windows deve ser bloqueado: {:?}",
            res_locked
        );
    }

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_quarentena_exige_confirmacao_dupla_e_detecta_adulteracao_sha256() {
    let temp_dir = std::env::temp_dir().join(format!(
        "huginn_test_quar_confirm_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let quar_dir = temp_dir.join("quarantine");
    fs::create_dir_all(&temp_dir).unwrap();

    let sample = temp_dir.join("amostra.bin");
    fs::write(&sample, b"CONTEUDO_ORIGINAL_VERIFICADO").unwrap();

    let quarentena = Quarentena::new_with_dir(temp_dir.join("sec.db"), quar_dir);

    let sem_conf = quarentena.isolar_arquivo_confirmado(&sample, "Teste sem confirmação", false);
    assert_eq!(sem_conf.unwrap_err(), QuarantineError::ConfirmationRequired);
    assert!(
        sample.exists(),
        "Arquivo não deve ser movido quando confirmacao_dupla == false"
    );

    let item = quarentena
        .isolar_arquivo_confirmado(&sample, "Teste com dupla confirmação", true)
        .expect("Isolamento com confirmação dupla deve suceder");
    assert!(!sample.exists());
    assert!(Path::new(&item.caminho_quarentena).exists());

    // Adulteração do artefato isolado deve impedir restauração
    fs::write(&item.caminho_quarentena, b"BYTES_ADULTERADOS_EM_DISCO").unwrap();
    let res_restore = quarentena.restaurar(item.id, None);
    assert!(
        res_restore.is_err(),
        "Restauração deve falhar quando o hash SHA-256 do arquivo .quar diverge"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}
