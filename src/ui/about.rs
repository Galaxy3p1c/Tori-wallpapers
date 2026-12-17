use crate::app::{ToriApp, Message};
use cosmic::iced::alignment::Horizontal;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

impl ToriApp {
    pub(crate) fn view_about(&self) -> Element<'_, Message> {
        let col = widget::column::with_capacity(6)
            .spacing(18)
            .padding(24)
            .align_x(Horizontal::Center)
            .width(Length::Fill);

        // Official vector logo: purple line-art mountains on a black rounded square.
        let logo_widget = widget::icon::from_svg_bytes(
            include_bytes!("../../resources/icons/hicolor/scalable/apps/io.github.tori.Tori.svg")
        )
        .icon()
        .size(96);

        let title_box = widget::column::with_capacity(3)
            .spacing(6)
            .align_x(Horizontal::Center)
            .push(widget::text::title1("Tori Wallpaper"))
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
                    .push(widget::text::body("Tori contributors"))
            )
            .push(
                widget::row::with_capacity(2)
                    .spacing(20)
                    .align_y(Alignment::Center)
                    .push(widget::text::body(self.language.about_license_lbl()).width(Length::Fixed(140.0)))
                    .push(widget::text::body("GNU General Public License v3.0 (GPL-3.0)"))
            );

        let links = widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(
                widget::button::standard(self.language.about_github_btn())
                    .leading_icon(widget::icon::from_name("web-browser-symbolic"))
                    .on_press(Message::OpenGitHub)
            )
            .push(
                widget::button::standard(self.language.about_restart_btn())
                    .leading_icon(widget::icon::from_name("system-restart-symbolic"))
                    .on_press(Message::RestartApp)
            );

        col.push(logo_widget)
            .push(title_box)
            .push(info_card)
            .push(links)
            .into()
    }
}
