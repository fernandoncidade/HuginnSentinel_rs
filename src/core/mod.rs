// SPDX-License-Identifier: AGPL-3.0-only

pub mod error;
pub mod event;
pub mod legal_acceptance;
pub mod scan_monitor_config;
pub mod types;

pub use error::{AppError, AppResult};
pub use event::EventModel;
pub use legal_acceptance::{LEGAL_TERMS_VERSION, LegalAcceptanceConfig};
pub use scan_monitor_config::{MonitorActionOption, ScanActionOption, ScanMonitorConfig};
pub use types::{FileCategory, OperationType, RiskLevel};
