use crate::app::{ToriApp, Message};
use cosmic::iced::alignment::Horizontal;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

use super::style;

impl ToriApp {
    pub(crate) fn view_now_playing_bar(&self) -> Element<'_, Message> {
        let has_wallpapers = !self.config.wallpapers.is_empty();

        let (wall_title, out_label) = if let Some(curr) = &self.config.current {
            let p = std::path::Path::new(curr);
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| self.language.bar_active_title_default().into());
            let out = self
                .config
                .wallpapers
                .keys()
                .map(|k| if k == "*" { self.language.monitors_all_displays().to_string() } else { k.clone() })
                .collect::<Vec<_>>()
                .join(", ");
            let base_label = self.language.bar_display_label(&out);
            let rot_badge = if self.config.rotation {
                if self.config.rotation_only_favorites {
                    format!(" • ♥ {}m", self.config.interval)
                } else {
                    format!(" • ⟳ {}m", self.config.interval)
                }
            } else {
                String::new()
            };
            (name, format!("{}{}", base_label, rot_badge))
        } else {
            (self.language.bar_idle_title().into(), self.language.bar_idle_desc().into())
        };

        let is_paused = self.is_paused;
        let is_muted = self.config.mute;
        let volume = self.config.volume;
        let hwdec = &self.config.hwdec;
        let lang = self.language;

        // Previous & Next buttons with tooltips
        let prev_btn = widget::button::icon(widget::icon::from_name("media-skip-backward-symbolic"))
            .tooltip(lang.bar_prev())
            .on_press_maybe(if has_wallpapers { Some(Message::PrevWallpaper) } else { None });

        let next_btn = widget::button::icon(widget::icon::from_name("media-skip-forward-symbolic"))
            .tooltip(lang.bar_next())
            .on_press_maybe(if has_wallpapers { Some(Message::NextWallpaper) } else { None });

        // Play / Pause toggle with tooltip and suggested highlight when paused
        let play_pause_btn = if is_paused {
            widget::button::icon(widget::icon::from_name("media-playback-start-symbolic"))
                .medium()
                .class(style::play_button())
                .tooltip(lang.bar_resume())
                .on_press_maybe(if has_wallpapers { Some(Message::TogglePause) } else { None })
        } else {
            widget::button::icon(widget::icon::from_name("media-playback-pause-symbolic"))
                .medium()
                .class(style::play_button())
                .tooltip(lang.bar_pause())
                .on_press_maybe(if has_wallpapers { Some(Message::TogglePause) } else { None })
        };

        // Mute / Unmute toggle with tooltip and suggested highlight when sound is active
        let mute_btn = if is_muted {
            widget::button::icon(widget::icon::from_name("audio-volume-muted-symbolic"))
                .tooltip(lang.bar_muted())
                .on_press(Message::ToggleMute(false))
        } else {
            widget::button::icon(widget::icon::from_name("audio-volume-high-symbolic"))
                .tooltip(format!("{}: {}%", lang.bar_audio_active(), volume))
                .on_press(Message::ToggleMute(true))
        };

        // Stop button with tooltip and destructive styling
        let stop_btn = widget::button::icon(widget::icon::from_name("process-stop-symbolic"))
            .tooltip(lang.bar_stop())
            .on_press_maybe(if has_wallpapers { Some(Message::StopWallpaper(None)) } else { None });

        let center_controls = {
            let mut row = widget::row::with_capacity(8)
                .spacing(6)
                .align_y(Alignment::Center)
                .push(prev_btn)
                .push(play_pause_btn)
                .push(next_btn)
                .push(widget::space::horizontal().width(Length::Fixed(10.0)))
                .push(mute_btn);
            if !is_muted {
                row = row
                    .push(widget::slider(0..=100, volume, Message::ChangeVolume).width(Length::Fixed(90.0)))
                    .push(widget::text::caption(format!("{}%", volume)).class(style::muted_text()));
            }
            row.push(stop_btn)
        };

        // Left: thumbnail of the wallpaper in use + title.
        let current_thumb = self.config.current.as_ref().and_then(|curr| {
            self.videos
                .iter()
                .find(|v| v.path.to_string_lossy() == curr.as_str())
                .and_then(|v| v.thumb_path.clone())
        });
        let thumb: Element<'_, Message> = match current_thumb {
            Some(t) => widget::image(t)
                .width(Length::Fixed(80.0))
                .height(Length::Fixed(45.0))
                .content_fit(cosmic::iced::ContentFit::Cover)
                .border_radius(8.0)
                .into(),
            None => widget::container(widget::icon::from_name("image-x-generic-symbolic").size(20))
                .width(Length::Fixed(80.0))
                .height(Length::Fixed(45.0))
                .align_x(Horizontal::Center)
                .align_y(cosmic::iced::alignment::Vertical::Center)
                .class(style::badge_accent(true))
                .into(),
        };

        let mut titles = widget::column::with_capacity(3).spacing(1);
        if self.config.current.is_some() {
            titles = titles.push(widget::text::caption_heading(lang.bar_now_playing()).class(cosmic::theme::Text::Accent));
        }
        titles = titles
            .push(widget::text::heading(wall_title))
            .push(widget::text::caption(out_label).class(style::muted_text()));

        let left = widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .push(thumb)
            .push(titles);

        // Right: which engine is drawing the wallpaper.
        let env = crate::desktop::DesktopEnv::get();
        let right = widget::column::with_capacity(2)
            .spacing(2)
            .align_x(Horizontal::Right)
            .width(Length::Fill)
            .push(widget::text::caption(format!("{} · {}", env.family_name(), env.backend_name())).class(style::muted_text()))
            .push(widget::text::caption(lang.bar_gpu_accel(hwdec)).class(style::muted_text()));

        let bar_content = widget::row::with_capacity(3)
            .spacing(16)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .push(left)
            .push(center_controls)
            .push(right);

        Element::from(
            widget::container(bar_content)
                .padding([10, 16])
                .width(Length::Fill)
                .class(style::panel()),
        )
    }
}
