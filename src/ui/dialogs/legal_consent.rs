// SPDX-License-Identifier: AGPL-3.0-only

use egui::{Color32, RichText, ScrollArea};

use super::about::{AboutDialog, AboutTab};
use crate::locale::{IDIOMAS_SUPORTADOS, Localizer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentTab {
    Eula,
    Privacidade,
    Clc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentAction {
    None,
    Accepted,
    Declined,
}

/// Modal clickwrap exibido na primeira execução para ciência e aceite expresso dos termos legais.
pub struct LegalConsentDialog {
    pub aberto: bool,
    pub tab_ativa: ConsentTab,
    pub aceitou_termos: bool,
}

impl Default for LegalConsentDialog {
    fn default() -> Self {
        Self {
            aberto: false,
            tab_ativa: ConsentTab::Eula,
            aceitou_termos: false,
        }
    }
}

impl LegalConsentDialog {
    /// Renderiza o modal bloqueante de aceite legal e retorna a ação do usuário.
    pub fn mostrar(&mut self, ctx: &egui::Context, loc: &Localizer) -> ConsentAction {
        if !self.aberto {
            return ConsentAction::None;
        }

        let mut action = ConsentAction::None;
        let current_lang = loc.idioma_atual();

        egui::Window::new(format!("⚖️ {}", loc.t("legal_consent_title")))
            .id(egui::Id::unique("dialog_legal_consent_clickwrap"))
            .collapsible(false)
            .resizable(true)
            .default_size([760.0, 560.0])
            .min_size([620.0, 460.0])
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(loc.t("legal_consent_subtitle"))
                            .size(13.0)
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (code, _) in IDIOMAS_SUPORTADOS.iter().rev() {
                            let short = match *code {
                                "pt_BR" => "PT",
                                "en_US" => "EN",
                                "es_ES" => "ES",
                                "fr_FR" => "FR",
                                "it_IT" => "IT",
                                "de_DE" => "DE",
                                _ => code,
                            };
                            if ui.selectable_label(current_lang == *code, short).clicked() {
                                loc.set_idioma(code);
                            }
                        }
                        ui.label(
                            RichText::new(loc.t("legal_consent_language_label"))
                                .size(11.5)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                });

                ui.add_space(6.0);

                let banner_bg = if ui.visuals().dark_mode {
                    Color32::from_rgb(56, 38, 12)
                } else {
                    Color32::from_rgb(255, 244, 224)
                };
                let banner_fg = if ui.visuals().dark_mode {
                    Color32::from_rgb(255, 204, 128)
                } else {
                    Color32::from_rgb(138, 72, 0)
                };
                egui::Frame::group(ui.style())
                    .fill(banner_bg)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "⚠️ {}",
                                loc.t("legal_consent_quarantine_banner")
                            ))
                            .size(12.0)
                            .color(banner_fg),
                        );
                    });

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab_ativa, ConsentTab::Eula, loc.t("tab_eula"));
                    ui.selectable_value(
                        &mut self.tab_ativa,
                        ConsentTab::Privacidade,
                        loc.t("tab_privacy"),
                    );
                    ui.selectable_value(&mut self.tab_ativa, ConsentTab::Clc, loc.t("tab_clc"));
                });

                ui.separator();

                let about_tab = match self.tab_ativa {
                    ConsentTab::Eula => AboutTab::Eula,
                    ConsentTab::Privacidade => AboutTab::Privacidade,
                    ConsentTab::Clc => AboutTab::Clc,
                };
                let texto = AboutDialog::obter_texto_aba(about_tab, &loc.idioma_atual());

                let scroll_h = (ui.available_height() - 95.0).max(200.0);
                ScrollArea::vertical()
                    .id_salt("legal_consent_scroll")
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(RichText::new(texto).size(12.5));
                    });

                ui.separator();
                ui.add_space(4.0);

                ui.checkbox(&mut self.aceitou_termos, loc.t("legal_consent_checkbox"));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui
                        .button(format!("❌ {}", loc.t("legal_consent_decline_btn")))
                        .clicked()
                    {
                        action = ConsentAction::Declined;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = ui.add_enabled(
                            self.aceitou_termos,
                            egui::Button::new(format!("✅ {}", loc.t("legal_consent_accept_btn"))),
                        );
                        if btn.clicked() {
                            action = ConsentAction::Accepted;
                        }
                    });
                });
            });

        action
    }
}
