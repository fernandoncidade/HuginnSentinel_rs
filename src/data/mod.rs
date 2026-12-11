// SPDX-License-Identifier: AGPL-3.0-only

pub mod charts;
pub mod generator;
pub mod render;

pub use charts::TipoGrafico;
pub use generator::{ChartData, GeradorEstatisticas};
pub use render::renderizar_grafico;
