// SPDX-License-Identifier: AGPL-3.0-only

pub mod localizer;
pub mod manual;

pub use localizer::{IDIOMAS_SUPORTADOS, Localizer};
pub use manual::{ManualDetails, ManualSection, obter_secoes_manual};
