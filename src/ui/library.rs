use crate::app::{ToriApp, LibraryFilter, LibrarySort, Message};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

use super::style;

impl ToriApp {
    pub(crate) fn view_library(&self) -> Element<'_, Message> {
        let lang = self.language;
        let label = |es, en| match lang {
            crate::i18n::Language::Es => es,
            crate::i18n::Language::En => en,
        };
        let (count_all, count_live, count_static, count_favorites) = self.category_counts;

        // Section heading: title + one-line summary of the library.
        let heading = widget::column::with_capacity(2)
            .spacing(2)
            .width(Length::Fill)
            .push(widget::text::heading(label("Galería", "Gallery")))
            .push(widget::text::body(lang.library_summary(count_all, count_live, count_static)).class(style::muted_text()));

        let search_input = widget::text_input::search_input(lang.library_search_placeholder(), &self.search_query)
            .on_input(Message::SearchChanged)
            .width(Length::Fixed(220.0));

        let (sort_icon, sort_label) = match self.library_sort {
            LibrarySort::Newest => ("view-sort-descending-symbolic", lang.library_sort_newest()),
            LibrarySort::Oldest => ("view-sort-ascending-symbolic", lang.library_sort_oldest()),
        };
        let sort_btn = widget::button::icon(widget::icon::from_name(sort_icon))
            .tooltip(sort_label)
            .on_press(Message::ToggleLibrarySort);

        let heading_row = widget::row::with_capacity(3)
            .spacing(10)
            .align_y(Alignment::Center)
            .push(heading)
            .push(search_input)
            .push(sort_btn);

        // Filter chips: label + count, solid purple when selected.
        let chip = |label: &'static str, icon: &'static str, count: usize, filter: LibraryFilter| {
            let selected = self.library_filter == filter;
            let content = widget::row::with_capacity(3)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(widget::icon::from_name(icon).size(16))
                .push(widget::text::body(label))
                .push(widget::text::caption(count.to_string()));
            widget::button::custom(content)
                .padding([7, 14])
                .class(style::chip(selected))
                .on_press(Message::SelectLibraryFilter(filter))
        };

        let open_folder_btn = widget::button::icon(widget::icon::from_name("folder-open-symbolic"))
            .tooltip(lang.library_open_folder_tip())
            .on_press(Message::OpenWallpapersFolder);

        let filter_bar = widget::row::with_capacity(6)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(chip(lang.library_filter_all(), "view-grid-symbolic", count_all, LibraryFilter::All))
            .push(chip(lang.library_filter_live(), "video-x-generic-symbolic", count_live, LibraryFilter::Live))
            .push(chip(lang.library_filter_static(), "image-x-generic-symbolic", count_static, LibraryFilter::Static))
            .push(chip(label("Guardados", "Saved"), "emblem-favorite-symbolic", count_favorites, LibraryFilter::Favorites))
            .push(widget::space::horizontal())
            .push(open_folder_btn);

        let mut top_section = widget::column::with_capacity(4)
            .spacing(8)
            .push(widget::container(widget::column::with_capacity(2)
                .spacing(6).push(heading_row).push(filter_bar)).padding(8).class(style::glass_bar()));

        // Favorites quick-rotation banner when browsing Favorites filter tab
        if self.library_filter == LibraryFilter::Favorites && count_favorites > 0 {
            let is_fav_rotation = self.config.rotation && self.config.rotation_only_favorites;
            let heart_icon = widget::icon::from_name("emblem-favorite-symbolic").size(24);

            let banner_info = if is_fav_rotation {
                let is_random = self.config.order == "random";
                widget::column::with_capacity(2)
                    .spacing(2)
                    .push(widget::text::title3(self.language.library_favs_rotation_title()))
                    .push(widget::text::caption(self.language.library_favs_banner_desc_active(count_favorites, self.config.interval, is_random)))
            } else {
                widget::column::with_capacity(2)
                    .spacing(2)
                    .push(widget::text::title3(self.language.library_favs_rotation_title()))
                    .push(widget::text::caption(self.language.library_favs_banner_desc_idle(count_favorites)))
            };

            let mut banner_actions = widget::row::with_capacity(2)
                .spacing(8)
                .align_y(Alignment::Center);

            if is_fav_rotation {
                banner_actions = banner_actions.push(
                    widget::button::standard(self.language.library_favs_stop_rotation())
                        .leading_icon(widget::icon::from_name("media-playback-pause-symbolic"))
                        .on_press(Message::ToggleRotation(false))
                );
            } else {
                banner_actions = banner_actions.push(
                    widget::button::suggested(self.language.library_favs_start_rotation())
                        .leading_icon(widget::icon::from_name("media-playlist-repeat-symbolic"))
                        .on_press(Message::StartFavoritesRotation)
                );
            }

            banner_actions = banner_actions.push(
                widget::button::icon(widget::icon::from_name("preferences-system-symbolic"))
                    .tooltip(self.language.library_favs_rotation_settings())
                    .on_press(Message::NavigateToPage(crate::app::Page::Settings))
            );

            let banner_row = widget::row::with_capacity(3)
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(heart_icon)
                .push(widget::container(banner_info).width(Length::Fill))
                .push(banner_actions);

            let banner_box = widget::container(banner_row)
                .padding([12, 16])
                .width(Length::Fill)
                .class(style::panel());

            top_section = top_section.push(banner_box);
        }

        // Target display selector chips
        if self.outputs.len() > 1 {
            let mut out_row = widget::row::with_capacity(self.outputs.len() + 2)
                .spacing(8)
                .align_y(Alignment::Center);

            out_row = out_row.push(widget::text::body(self.language.library_target_output_label()));

            let all_sel = self.selected_output == "*";
            let all_chip = if all_sel {
                widget::button::suggested(self.language.monitors_all_displays())
            } else {
                widget::button::standard(self.language.monitors_all_displays())
            }
            .leading_icon(widget::icon::from_name("video-display-symbolic"))
            .on_press(Message::SelectOutput("*".into()));
            out_row = out_row.push(all_chip);

            for out in &self.outputs {
                let is_sel = self.selected_output == out.name;
                let chip = if is_sel {
                    widget::button::suggested(&out.name)
                } else {
                    widget::button::standard(&out.name)
                }
                .leading_icon(widget::icon::from_name("video-display-symbolic"))
                .on_press(Message::SelectOutput(out.name.clone()));
                out_row = out_row.push(chip);
            }

            top_section = top_section.push(widget::scrollable::horizontal(out_row));
        }

        if self.videos.is_empty() {
            let logo = widget::icon::from_svg_bytes(
                include_bytes!("../../resources/icons/hicolor/scalable/apps/io.github.tori.Tori.svg").as_slice(),
            )
            .icon()
            .size(112);

            let actions = widget::row::with_capacity(2)
                .spacing(12)
                .push(
                    widget::button::standard(lang.library_btn_add_folder())
                        .leading_icon(widget::icon::from_name("folder-new-symbolic"))
                        .on_press(Message::PickFolder),
                )
                .push(
                    widget::button::suggested(lang.library_btn_add_video())
                        .leading_icon(widget::icon::from_name("list-add-symbolic"))
                        .on_press(Message::PickVideoFile),
                );

            let empty_card = widget::container(
                widget::column::with_capacity(4)
                    .spacing(16)
                    .align_x(Horizontal::Center)
                    .push(logo)
                    .push(widget::text::title2(lang.library_empty_title()))
                    .push(
                        widget::text::body(lang.library_empty_desc())
                            .class(style::muted_text())
                            .align_x(Horizontal::Center),
                    )
                    .push(actions),
            )
            .padding([40, 48])
            .max_width(560.0)
            .class(style::panel());

            return Element::from(
                widget::container(empty_card)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
            );
        }

        let search_trimmed = self.search_query.trim();
        let query_lower = if search_trimmed.is_empty() {
            None
        } else {
            Some(search_trimmed.to_lowercase())
        };

        let filtered_videos: Vec<_> = self.videos.iter().filter(|v| {
            let match_type = match self.library_filter {
                LibraryFilter::All => true,
                LibraryFilter::Live => v.is_video,
                LibraryFilter::Static => !v.is_video,
                LibraryFilter::Favorites => self.favorites_set.contains(v.path.to_string_lossy().as_ref()),
            };

            if !match_type {
                return false;
            }

            if let Some(ref q) = query_lower {
                v.name_lower.contains(q)
            } else {
                true
            }
        }).collect();

        if filtered_videos.is_empty() {
            let empty_content = if self.library_filter == LibraryFilter::Favorites {
                widget::column::with_capacity(4)
                    .spacing(10)
                    .align_x(Horizontal::Center)
                    .push(widget::icon::from_name("emblem-favorite-symbolic").size(48))
                    .push(widget::text::title3(self.language.library_favorites_empty()))
                    .push(widget::text::caption(self.language.library_favorites_empty_desc()))
                    .push(
                        widget::button::standard(self.language.library_filter_all())
                            .leading_icon(widget::icon::from_name("view-grid-symbolic"))
                            .on_press(Message::SelectLibraryFilter(LibraryFilter::All))
                    )
            } else {
                widget::column::with_capacity(2)
                    .spacing(8)
                    .align_x(Horizontal::Center)
                    .push(widget::text::title3(self.language.library_filter_empty()))
                    .push(
                        widget::button::standard(self.language.library_filter_all())
                            .leading_icon(widget::icon::from_name("view-grid-symbolic"))
                            .on_press(Message::SelectLibraryFilter(LibraryFilter::All))
                    )
            };

            let empty_filter_msg = widget::container(empty_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center);

            return Element::from(
                widget::column::with_capacity(2)
                    .spacing(14)
                    .push(top_section)
                    .push(empty_filter_msg)
            );
        }

        let selected = filtered_videos
            .iter()
            .copied()
            .find(|video| self.library_preview.as_ref() == Some(&video.path))
            .or_else(|| {
                self.config.wallpapers.get(&self.selected_output)
                    .or(self.config.current.as_ref())
                    .and_then(|current| filtered_videos.iter().copied().find(|video| {
                        video.path.as_path() == std::path::Path::new(current)
                    }))
            })
            .unwrap_or(filtered_videos[0]);

        // Posters only: choosing a thumbnail neither starts playback nor
        // changes the desktop. This also keeps the gallery motion-free.
        let preview: Element<'_, Message> = match poster_path(selected) {
            Some(path) => widget::image(path.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(cosmic::iced::ContentFit::Cover)
                .border_radius(style::CARD_RADIUS)
                .into(),
            None => widget::container(widget::text::caption(lang.library_extracting_frame()))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::panel())
                .into(),
        };
        let is_favorite = self.favorites_set.contains(selected.path.to_string_lossy().as_ref());
        let apply = widget::button::custom(widget::text::heading(label("Aplicar fondo", "Apply wallpaper")))
            .padding([9, 15])
            .class(style::mint_apply())
            .on_press(Message::ApplyWallpaper {
                video_path: selected.path.clone(),
                output: self.selected_output.clone(),
            });
        let favorite = widget::button::icon(widget::icon::from_name("emblem-favorite-symbolic"))
            .tooltip(if is_favorite { lang.library_fav_remove() } else { lang.library_fav_add() })
            .class(style::overlay_button(is_favorite))
            .on_press(Message::ToggleFavorite(selected.path.clone()));
        let mut details = widget::column::with_capacity(6)
            .spacing(8)
            .push(widget::text::heading(label("Apariencia", "Appearance")))
            .push(widget::text::body(short_name(&selected.name, 24)))
            .push(widget::text::caption(if selected.is_video {
                label("Fotograma de vista previa", "Preview frame")
            } else {
                lang.library_kind_image()
            }).class(style::muted_text()))
            .push(widget::button::standard(if self.config.auto_theme {
                label("Tema del sistema: sí", "System theme: on")
            } else {
                label("Tema del sistema: no", "System theme: off")
            }).on_press(Message::ToggleAutoTheme(!self.config.auto_theme)))
            .push(widget::row::with_capacity(2).spacing(6).align_y(Alignment::Center)
                .push(apply)
                .push(favorite));

        if self.config.custom_videos.iter().any(|path| path.as_str() == selected.path.to_string_lossy().as_ref()) {
            details = details.push(
                widget::button::icon(widget::icon::from_name("list-remove-symbolic"))
                    .tooltip(lang.library_remove_from_library())
                    .on_press(Message::RemoveWallpaperFromLibrary(selected.path.clone())),
            );
        }

        let hero = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(widget::container(preview).width(Length::Fill).height(Length::Fill))
            .push(widget::container(details).padding(14).width(Length::Fixed(240.0)).class(style::panel()));

        let mut thumbnails = widget::row::with_capacity(self.library_limit.min(filtered_videos.len()) + 1)
            .align_y(Alignment::Center)
            .spacing(10);
        let has_more = filtered_videos.len() > self.library_limit;
        for video in filtered_videos.iter().copied().take(self.library_limit) {
            let thumb: Element<'_, Message> = match poster_path(video) {
                Some(path) => widget::image(path.clone())
                    .width(Length::Fixed(111.0))
                    .height(Length::Fixed(63.0))
                    .content_fit(cosmic::iced::ContentFit::Cover)
                    .border_radius(style::THUMB_RADIUS)
                    .into(),
                None => widget::container(widget::icon::from_name("video-x-generic-symbolic").size(23))
                    .width(Length::Fixed(111.0))
                    .height(Length::Fixed(63.0))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
                    .into(),
            };
            let tile = widget::column::with_capacity(2)
                .spacing(3)
                .align_x(Horizontal::Center)
                .push(thumb)
                .push(widget::text::caption(short_name(&video.name, 13)));
            thumbnails = thumbnails.push(widget::button::custom(tile)
                .padding(4)
                .class(style::chip(video.path == selected.path))
                .on_press(Message::PreviewWallpaper(video.path.clone())));
        }
        if has_more {
            thumbnails = thumbnails.push(widget::button::standard(lang.library_btn_load_more())
                .on_press(Message::LoadMoreLibraryWallpapers));
        }

        widget::column::with_capacity(3)
            .spacing(10)
            .height(Length::Fill)
            .push(top_section)
            .push(hero)
            .push(widget::scrollable::horizontal(thumbnails).width(Length::Fill))
            .into()
    }
}

fn poster_path(video: &crate::scanner::VideoItem) -> Option<&std::path::PathBuf> {
    video.thumb_path.as_ref().or_else(|| (!video.is_video).then_some(&video.path))
}

fn short_name(name: &str, max_chars: usize) -> String {
    if name.chars().count() > max_chars {
        format!("{}…", name.chars().take(max_chars.saturating_sub(1)).collect::<String>())
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::short_name;

    #[test]
    fn labels_are_shortened_without_breaking_unicode() {
        assert_eq!(short_name("luz", 3), "luz");
        assert_eq!(short_name("🌙 atracción", 4), "🌙 a…");
    }
}
