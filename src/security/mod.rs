// SPDX-License-Identifier: AGPL-3.0-only

pub mod attribution;
pub mod baseline;
pub mod diff;
pub mod evidence;
pub mod executable_intel;
pub mod manager;
pub mod multi_directory;
pub mod quarantine;
pub mod risk_score;
pub mod rules;
pub mod sessions;

pub use attribution::AtribuicaoForense;
pub use baseline::{BaselineCriptografico, BaselineStatus};
pub use diff::DiffConteudo;
pub use evidence::ExportacaoEvidencia;
pub use executable_intel::{ExecutableIntelResult, analisar_executavel};
pub use manager::SecurityManager;
pub use multi_directory::{MonitoringProfile, MultiDiretorio};
pub use quarantine::{
    QuarantineError, QuarantinedItem, Quarentena, validar_caminho_para_quarentena,
};
pub use risk_score::ScoreRisco;
pub use rules::{MotorRegras, SecurityRuleMatch};
pub use sessions::{CorrelacaoSessoes, SessionSummary};
