use crate::app::{FluxApp, Message};
use cosmic::iced::alignment::Horizontal;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

impl FluxApp {
    pub(crate) fn view_about(&self) -> Element<'_, Message> {
        let mut col = widget::column::with_capacity(6)
            .spacing(18)
            .padding(24)
            .align_x(Horizontal::Center)
            .width(Length::Fill);

        // Official high-resolution vector logo (green "F" mark, vectorised from logo.png)
        let logo_widget = widget::icon::from_svg_bytes(
            include_bytes!("../../resources/icons/hicolor/scalable/apps/io.github.flux.Flux.svg")
        )
        .icon()
        .size(96);

        let title_box = widget::column::with_capacity(3)
            .spacing(6)
            .align_x(Horizontal::Center)
            .push(widget::text::title1("Flux"))
            .push(widget::text::body(self.language.about_tagline()))
            .push(widget::text::caption(self.language.about_version_info()));

        let info_card = widget::column::with_capacity(3)
            .spacing(12)
            .padding(18)
            .width(Length::Fixed(560.0))
            .push(
                widget::row::with_capacity(2)
                    .spacing(20)
                    .align_y(Alignment::Center)
                    .push(widget::text::body(self.language.about_developer_lbl()).width(Length::Fixed(140.0)))
                    .push(widget::text::body("Flux contributors"))
            )
            .push(
                widget::row::with_capacity(2)
                    .spacing(20)
                    .align_y(Alignment::Center)
                    .push(widget::text::body(self.language.about_license_lbl()).width(Length::Fixed(140.0)))
                    .push(widget::text::body("GNU General Public License v3.0 (GPL-3.0)"))
            );

        // Software Updates Card

                        let content_row = widget::row::with_capacity(2)
                            .spacing(16)
                            .align_y(Alignment::Center)
                            .push(widget::text::body(badge_text))
                            .push(update_btn);

                        u_col = u_col.push(content_row);
                        if !notes.trim().is_empty() {
                            let clean_notes = if notes.len() > 180 {
                                format!("{}...", &notes[..180])
                            } else {
                                notes.clone()
                            };
                            u_col = u_col.push(widget::text::caption(clean_notes));
                        }
                    }
                    crate::app::UpdateStatus::Downloading => {
                        let row = widget::row::with_capacity(2)
                            .spacing(12)
                            .align_y(Alignment::Center)
                            .push(widget::icon::from_name("process-working-symbolic"))
                            .push(widget::text::body(self.language.about_updating()));
                        u_col = u_col.push(row);
                    }
                    crate::app::UpdateStatus::UpdatedSuccess { new_version } => {
                        let row = widget::row::with_capacity(2)
                            .spacing(16)
                            .align_y(Alignment::Center)
                            .push(widget::text::body(format!("🎉 ¡Flux actualizada a {}!", new_version)))
                            .push(
                                widget::button::suggested(self.language.about_restart_btn())
                                    .leading_icon(widget::icon::from_name("system-restart-symbolic"))
                                    .on_press(Message::RestartApp)
                            );
                        u_col = u_col.push(row);
                    }
                    crate::app::UpdateStatus::Error(err) => {
                        let row = widget::row::with_capacity(2)
                            .spacing(16)
                            .align_y(Alignment::Center)
                            .push(widget::text::caption(format!("Error: {}", err)))
                            .push(
                                widget::button::standard(self.language.about_check_updates_btn())
                                    .leading_icon(widget::icon::from_name("view-refresh-symbolic"))
                                    .on_press(Message::CheckForUpdates { user_initiated: true })
                            );
                        u_col = u_col.push(row);
                    }
                }
            }

            widget::container(u_col)
        };

