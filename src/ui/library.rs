use crate::app::{ToriApp, LibraryFilter, LibrarySort, Message};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

use super::style;

impl ToriApp {
    pub(crate) fn view_library(&self) -> Element<'_, Message> {
        let lang = self.language;
        let (count_all, count_live, count_static, count_favorites) = self.category_counts;

        // Section heading: title + one-line summary of the library.
        let heading = widget::column::with_capacity(2)
            .spacing(2)
            .width(Length::Fill)
            .push(widget::text::title2(lang.nav_library()))
            .push(widget::text::body(lang.library_summary(count_all, count_live, count_static)).class(style::muted_text()));

        let search_input = widget::text_input::search_input(lang.library_search_placeholder(), &self.search_query)
            .on_input(Message::SearchChanged)
            .width(Length::Fixed(300.0));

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
            .push(chip(lang.library_filter_favorites(), "emblem-favorite-symbolic", count_favorites, LibraryFilter::Favorites))
            .push(widget::space::horizontal())
            .push(open_folder_btn);

        let mut top_section = widget::column::with_capacity(4)
            .spacing(16)
            .push(heading_row)
            .push(filter_bar);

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

        let mut active_paths = std::collections::HashSet::with_capacity(self.config.wallpapers.len() + 1);
        for path in self.config.wallpapers.values() {
            active_paths.insert(path.as_str());
        }
        if let Some(ref curr) = self.config.current {
            active_paths.insert(curr.as_str());
        }

        let selected_output = self.selected_output.clone();
        let custom_videos = self.config.custom_videos.clone();
        let favorites_set = self.favorites_set.clone();
        let total_count = filtered_videos.len();
        let display_limit = self.library_limit.min(total_count);
        let has_more = total_count > display_limit;
        let displayed_videos: Vec<_> = filtered_videos.into_iter().take(display_limit).collect();
        let load_more_label = self.language.library_btn_load_more();

        let kind_video = lang.library_kind_video();
        let kind_image = lang.library_kind_image();
        let active_label = lang.library_active();
        let apply_label = lang.library_apply();
        let extracting_label = lang.library_extracting_frame();
        let remove_tip = lang.library_remove_from_library();
        let (fav_add_tip, fav_remove_tip) = (lang.library_fav_add(), lang.library_fav_remove());

        let grid = widget::responsive(move |size| {
            // Cards stretch to fill the row: as many columns of at least
            // MIN_CARD_W as fit, then share the leftover width evenly.
            const MIN_CARD_W: f32 = 250.0;
            const GAP: f32 = 18.0;
            const PAD: f32 = 8.0;
            let available_w = (size.width - 14.0).max(MIN_CARD_W);
            let cols = ((available_w + GAP) / (MIN_CARD_W + GAP)).floor().max(1.0) as usize;
            let card_w = ((available_w - GAP * (cols as f32 - 1.0)) / cols as f32).floor();
            let thumb_h = ((card_w - PAD * 2.0) * 9.0 / 16.0).round();

            let mut cards_column = widget::column::with_capacity(displayed_videos.len() / cols + 2)
                .spacing(GAP)
                .width(Length::Fill);

            for chunk in displayed_videos.chunks(cols) {
                let mut card_row = widget::row::with_capacity(chunk.len()).spacing(GAP);

                for video in chunk {
                    let path_str = video.path.to_string_lossy().to_string();
                    let is_active = active_paths.contains(path_str.as_str());
                    let is_fav = favorites_set.contains(path_str.as_str());
                    let apply_msg = Message::ApplyWallpaper {
                        video_path: video.path.clone(),
                        output: selected_output.clone(),
                    };

                    // Thumbnail, clickable to apply.
                    let thumb: Element<'_, Message> = match &video.thumb_path {
                        Some(thumb) => widget::image(thumb.clone())
                            .width(Length::Fill)
                            .height(Length::Fixed(thumb_h))
                            .content_fit(cosmic::iced::ContentFit::Cover)
                            .border_radius(style::THUMB_RADIUS)
                            .into(),
                        None => widget::container(widget::text::caption(extracting_label))
                            .width(Length::Fill)
                            .height(Length::Fixed(thumb_h))
                            .align_x(Horizontal::Center)
                            .align_y(Vertical::Center)
                            .class(style::badge())
                            .into(),
                    };
                    let mut thumb_area = widget::mouse_area(thumb);
                    if !is_active {
                        thumb_area = thumb_area.on_press(apply_msg.clone());
                    }

                    // Overlays: kind badge (left) and favourite / remove (right).
                    let (kind_icon, kind_text) = if video.is_video {
                        ("video-x-generic-symbolic", kind_video)
                    } else {
                        ("image-x-generic-symbolic", kind_image)
                    };
                    let kind_badge = widget::container(
                        widget::row::with_capacity(2)
                            .spacing(5)
                            .align_y(Alignment::Center)
                            .push(widget::icon::from_name(kind_icon).size(12))
                            .push(widget::text::caption(kind_text)),
                    )
                    .padding([3, 9])
                    .class(style::badge());

                    let fav_btn = widget::button::icon(widget::icon::from_name("emblem-favorite-symbolic"))
                        .extra_small()
                        .class(style::overlay_button(is_fav))
                        .tooltip(if is_fav { fav_remove_tip } else { fav_add_tip })
                        .on_press(Message::ToggleFavorite(video.path.clone()));

                    let mut overlay_row = widget::row::with_capacity(4)
                        .spacing(6)
                        .align_y(Alignment::Center)
                        .push(kind_badge)
                        .push(widget::space::horizontal());
                    // Files added one by one can be removed (the file stays on disk).
                    if custom_videos.contains(&path_str) {
                        overlay_row = overlay_row.push(
                            widget::button::icon(widget::icon::from_name("list-remove-symbolic"))
                                .extra_small()
                                .class(style::overlay_button(false))
                                .tooltip(remove_tip)
                                .on_press(Message::RemoveWallpaperFromLibrary(video.path.clone())),
                        );
                    }
                    overlay_row = overlay_row.push(fav_btn);

                    let thumb_stack = cosmic::iced::widget::Stack::new()
                        .width(Length::Fill)
                        .push(thumb_area)
                        .push(widget::container(overlay_row).padding(8).width(Length::Fill));

                    // Footer: name + size, and the apply action or "active" tag.
                    let name: String = if video.name.chars().count() > 26 {
                        format!("{}…", video.name.chars().take(25).collect::<String>())
                    } else {
                        video.name.clone()
                    };
                    let info = widget::column::with_capacity(2)
                        .spacing(2)
                        .width(Length::Fill)
                        .push(widget::text::heading(name))
                        .push(widget::text::caption(video.size_formatted.clone()).class(style::muted_text()));

                    let action: Element<'_, Message> = if is_active {
                        widget::container(
                            widget::row::with_capacity(2)
                                .spacing(6)
                                .align_y(Alignment::Center)
                                .push(widget::icon::from_name("emblem-ok-symbolic").size(14))
                                .push(widget::text::caption_heading(active_label)),
                        )
                        .padding([5, 12])
                        .class(style::badge_accent(false))
                        .into()
                    } else {
                        widget::button::custom(widget::text::caption_heading(apply_label))
                            .padding([5, 14])
                            .class(style::chip(false))
                            .on_press(apply_msg)
                            .into()
                    };

                    let footer = widget::row::with_capacity(2)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .padding([10, 6, 4, 6])
                        .push(info)
                        .push(action);

                    let card = widget::container(
                        widget::column::with_capacity(2).push(thumb_stack).push(footer),
                    )
                    .padding(PAD)
                    .width(Length::Fixed(card_w))
                    .class(style::card(is_active));

                    card_row = card_row.push(card);
                }
                cards_column = cards_column.push(card_row);
            }

            if has_more {
                let load_more_btn = widget::button::suggested(load_more_label)
                    .leading_icon(widget::icon::from_name("go-down-symbolic"))
                    .on_press(Message::LoadMoreLibraryWallpapers);

                cards_column = cards_column.push(
                    widget::container(load_more_btn)
                        .width(Length::Fill)
                        .align_x(Horizontal::Center)
                        .padding(16),
                );
            }

            // Bottom padding so the last row's shadow is not clipped.
            widget::container(cards_column).padding([4, 14, 18, 0]).into()
        });

        let main_layout = widget::column::with_capacity(2)
            .spacing(20)
            .push(top_section)
            .push(widget::scrollable(grid).height(Length::Fill));

        Element::from(main_layout)
    }
}
