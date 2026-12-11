// SPDX-License-Identifier: AGPL-3.0-only

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::utils::paths::obter_caminho_persistente;

/// Versão vigente dos termos legais exibidos no aceite inicial (clickwrap).
pub const LEGAL_TERMS_VERSION: &str = "2026.12.1.0-rev1";

/// Persistência local do consentimento inicial de EULA, Política de Privacidade e aviso operacional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LegalAcceptanceConfig {
    pub accepted: bool,
    pub accepted_version: String,
    pub accepted_at_utc: String,
    pub accepted_language: String,
}

impl LegalAcceptanceConfig {
    /// Caminho padrão do registro em `%LOCALAPPDATA%\HuginnSentinel\legal_acceptance.json`.
    pub fn caminho_padrao() -> PathBuf {
        obter_caminho_persistente().join("legal_acceptance.json")
    }

    /// Carrega o registro padrão ou retorna estado pendente de aceite.
    pub fn carregar() -> Self {
        Self::carregar_em(&Self::caminho_padrao())
    }

    /// Carrega o registro a partir de um arquivo específico.
    pub fn carregar_em(path: &Path) -> Self {
        if let Ok(bytes) = std::fs::read(path)
            && let Ok(cfg) = serde_json::from_slice::<Self>(&bytes)
        {
            return cfg;
        }
        Self::default()
    }

    /// Salva o registro no caminho padrão.
    pub fn salvar(&self) {
        let _ = self.salvar_em(&Self::caminho_padrao());
    }

    /// Salva o registro em um caminho específico.
    pub fn salvar_em(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Indica se o modal inicial de aceite deve ser exibido antes do uso do aplicativo.
    pub fn precisa_aceite(&self) -> bool {
        !self.accepted || self.accepted_version != LEGAL_TERMS_VERSION
    }

    /// Registra o aceite expresso pelo usuário com timestamp UTC e idioma utilizado.
    pub fn registrar_aceite(&mut self, lang: &str) {
        self.accepted = true;
        self.accepted_version = LEGAL_TERMS_VERSION.to_string();
        self.accepted_at_utc = chrono::Utc::now().to_rfc3339();
        self.accepted_language = lang.to_string();
    }
}
