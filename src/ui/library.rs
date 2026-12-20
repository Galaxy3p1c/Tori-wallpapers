use crate::app::{ToriApp, LibraryFilter, LibrarySort, Message};
use crate::config::{UiAccent, UiDensity, UiTheme};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::Element;

use super::style;

impl ToriApp {
    pub(crate) fn view_library(&self) -> Element<'_, Message> {
        let lang = self.language;
        let count_favorites = self.category_counts.3;

        let accent = style::accent(self.config.ui_accent);
        let in_saved = self.library_filter == LibraryFilter::Favorites;
        let segment = |text: String, selected: bool, msg: Message| glass_segment(text, selected, msg, accent);
        let glass_icon = |icon: &'static str, tip: String, active: bool, msg: Option<Message>| {
            glass_icon(icon, tip, active, msg, accent)
        };
        // The top bar adapts to the width it gets (sidebar open or not).
        let top_bar = widget::container(widget::responsive(move |size| self.library_top_bar(size.width)))
            .height(Length::Fixed(44.0));

        let mut top_section = widget::column::with_capacity(3).spacing(8).push(top_bar);

        // Favorites quick-rotation banner when browsing Saved.
        if in_saved && count_favorites > 0 {
            let is_fav_rotation = self.config.rotation && self.config.rotation_only_favorites;
            let desc = if is_fav_rotation {
                let is_random = self.config.order == "random";
                self.language.library_favs_banner_desc_active(count_favorites, self.config.interval, is_random)
            } else {
                self.language.library_favs_banner_desc_idle(count_favorites)
            };
            let banner_info = widget::column::with_capacity(2)
                .spacing(2)
                .push(widget::text::heading(self.language.library_favs_rotation_title()).class(style::on_glass_text(1.0)))
                .push(widget::text::caption(desc).class(style::on_glass_text(0.75)));

            let rotation_btn = if is_fav_rotation {
                widget::button::standard(self.language.library_favs_stop_rotation())
                    .leading_icon(widget::icon::from_name("media-playback-pause-symbolic"))
                    .on_press(Message::ToggleRotation(false))
            } else {
                widget::button::suggested(self.language.library_favs_start_rotation())
                    .leading_icon(widget::icon::from_name("media-playlist-repeat-symbolic"))
                    .on_press(Message::StartFavoritesRotation)
            };

            let banner_row = widget::row::with_capacity(4)
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::icon::from_name("emblem-favorite-symbolic").size(20))
                .push(widget::container(banner_info).width(Length::Fill))
                .push(rotation_btn)
                .push(glass_icon(
                    "preferences-system-symbolic",
                    self.language.library_favs_rotation_settings().to_string(),
                    false,
                    Some(Message::NavigateToPage(crate::app::Page::Settings)),
                ));

            top_section = top_section.push(
                widget::container(banner_row)
                    .padding([10, 14])
                    .width(Length::Fill)
                    .class(style::glass(0.62, style::CARD_RADIUS)),
            );
        }

        // Target display selector (only with two or more screens).
        if self.outputs.len() > 1 {
            let mut out_row = widget::row::with_capacity(self.outputs.len() + 2)
                .spacing(2)
                .align_y(Alignment::Center);
            out_row = out_row.push(
                widget::container(widget::text::caption(self.language.library_target_output_label()).class(style::on_glass_text(0.8)))
                    .padding([0, 10]),
            );
            out_row = out_row.push(segment(
                self.language.monitors_all_displays().to_string(),
                self.selected_output == "*",
                Message::SelectOutput("*".into()),
            ));
            for out in &self.outputs {
                out_row = out_row.push(segment(
                    out.name.clone(),
                    self.selected_output == out.name,
                    Message::SelectOutput(out.name.clone()),
                ));
            }
            top_section = top_section.push(
                widget::row::with_capacity(2).push(
                    widget::container(widget::scrollable::horizontal(out_row))
                        .padding(3)
                        .class(style::glass(0.55, style::PILL_RADIUS)),
                ),
            );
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

        let filtered_videos = self.library_items();

        let appearance_layer = self.appearance_open.then(|| self.view_appearance_panel(accent));

        if filtered_videos.is_empty() {
            let empty_content = if in_saved {
                widget::column::with_capacity(4)
                    .spacing(10)
                    .align_x(Horizontal::Center)
                    .push(widget::icon::from_name("emblem-favorite-symbolic").size(48))
                    .push(widget::text::title3(self.language.library_favorites_empty()))
                    .push(widget::text::caption(self.language.library_favorites_empty_desc()).class(style::on_glass_text(0.75)))
            } else {
                widget::column::with_capacity(1)
                    .spacing(8)
                    .align_x(Horizontal::Center)
                    .push(widget::text::title3(self.language.library_filter_empty()))
            }
            .push(
                widget::container(segment(
                    if in_saved { self.language.gallery_tab() } else { self.language.library_filter_all() }.to_string(),
                    false,
                    Message::SelectLibraryFilter(LibraryFilter::All),
                ))
                .padding(3)
                .class(style::glass(0.55, style::PILL_RADIUS)),
            );

            let foreground = widget::column::with_capacity(2)
                .padding(16)
                .push(top_section)
                .push(
                    widget::container(empty_content)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(Horizontal::Center)
                        .align_y(Vertical::Center),
                );
            return stage(None, foreground.into(), appearance_layer);
        }

        let selected = self.library_selected(&filtered_videos).unwrap_or(filtered_videos[0]);

        // Posters only: choosing a thumbnail neither starts playback nor
        // changes the desktop until "Apply wallpaper" is pressed.
        let backdrop: Element<'_, Message> = match poster_path(selected) {
            Some(path) => widget::image(path.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(cosmic::iced::ContentFit::Cover)
                .border_radius(style::CARD_RADIUS)
                .into(),
            None => widget::container(widget::text::caption(lang.library_extracting_frame()).class(style::on_glass_text(0.7)))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .into(),
        };

        let subtitle = if !selected.is_video {
            lang.gallery_kind_image()
        } else if selected.thumb_path.is_some() {
            lang.gallery_kind_live_frame()
        } else {
            lang.gallery_kind_live()
        };
        let title = widget::column::with_capacity(2)
            .spacing(0)
            .push(widget::text::title1(short_name(&selected.name, 48)).class(style::on_glass_text(1.0)))
            .push(widget::text::body(subtitle).class(style::on_glass_text(0.78)));

        // Bottom carousel.
        let (thumb_w, thumb_h, gap) = carousel_metrics(self.config.ui_density);
        let mut thumbnails = widget::row::with_capacity(self.library_limit.min(filtered_videos.len()) + 1)
            .align_y(Alignment::Center)
            .spacing(gap)
            .padding([2, 2, 12, 2]);
        let has_more = filtered_videos.len() > self.library_limit;
        for video in filtered_videos.iter().copied().take(self.library_limit) {
            let thumb: Element<'_, Message> = match poster_path(video) {
                Some(path) => widget::image(path.clone())
                    .width(Length::Fixed(thumb_w))
                    .height(Length::Fixed(thumb_h))
                    .content_fit(cosmic::iced::ContentFit::Cover)
                    .border_radius(style::THUMB_RADIUS)
                    .into(),
                None => widget::container(widget::icon::from_name("video-x-generic-symbolic").size(22))
                    .width(Length::Fixed(thumb_w))
                    .height(Length::Fixed(thumb_h))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
                    .class(style::glass(0.6, style::THUMB_RADIUS))
                    .into(),
            };
            let tile = widget::button::custom(thumb)
                .padding(3)
                .class(style::thumb_frame(video.path == selected.path, accent))
                .on_press(Message::PreviewWallpaper(video.path.clone()));
            thumbnails = thumbnails.push(widget::tooltip(
                tile,
                widget::text::caption(video.name.clone()),
                widget::tooltip::Position::Top,
            ));
        }
        if has_more {
            thumbnails = thumbnails.push(
                widget::container(segment(lang.library_btn_load_more().to_string(), false, Message::LoadMoreLibraryWallpapers))
                    .padding(3)
                    .class(style::glass(0.55, style::PILL_RADIUS)),
            );
        }

        // Actions: favourite, remove (own files), pause the active wallpaper
        // and the "Apply wallpaper" call to action.
        let is_favorite = self.favorites_set.contains(selected.path.to_string_lossy().as_ref());
        let mut actions = widget::row::with_capacity(5)
            .spacing(10)
            .align_y(Alignment::Center)
            .push(glass_icon(
                "emblem-favorite-symbolic",
                if is_favorite { lang.library_fav_remove() } else { lang.library_fav_add() }.to_string(),
                is_favorite,
                Some(Message::ToggleFavorite(selected.path.clone())),
            ));
        if self.config.custom_videos.iter().any(|path| path.as_str() == selected.path.to_string_lossy().as_ref()) {
            actions = actions.push(glass_icon(
                "list-remove-symbolic",
                lang.library_remove_from_library().to_string(),
                false,
                Some(Message::RemoveWallpaperFromLibrary(selected.path.clone())),
            ));
        }
        let has_active = !self.config.wallpapers.is_empty();
        actions = actions
            .push(glass_icon(
                if self.is_paused { "media-playback-start-symbolic" } else { "media-playback-pause-symbolic" },
                if self.is_paused { lang.gallery_resume_active() } else { lang.gallery_pause_active() }.to_string(),
                false,
                has_active.then_some(Message::TogglePause),
            ))
            .push(
                widget::button::custom(widget::text::title4(lang.gallery_apply()))
                    .padding([10, 24])
                    .class(style::apply_button(accent))
                    .on_press(Message::ApplyWallpaper {
                        video_path: selected.path.clone(),
                        output: self.selected_output.clone(),
                    }),
            );

        let bottom = widget::row::with_capacity(2)
            .spacing(16)
            .align_y(Alignment::Center)
            .push(widget::scrollable::horizontal(thumbnails).id(CAROUSEL_ID).width(Length::Fill))
            .push(actions);

        let foreground = widget::column::with_capacity(4)
            .padding(16)
            .spacing(12)
            .height(Length::Fill)
            .push(top_section)
            .push(widget::space::vertical())
            .push(title)
            .push(bottom);

        stage(Some(backdrop), foreground.into(), appearance_layer)
    }

    /// Floating top bar: Gallery / Saved switch, type filters, search and
    /// the Appearance button, on sober glass over the preview.
    fn library_top_bar(&self, width: f32) -> Element<'_, Message> {
        // Three layouts: everything, no counters, and a tight one for the
        // smallest window with the sidebar open.
        let narrow = width < 820.0;
        let tight = width < 660.0;
        let lang = self.language;
        let (count_all, count_live, count_static, count_favorites) = self.category_counts;
        let accent = style::accent(self.config.ui_accent);
        let in_saved = self.library_filter == LibraryFilter::Favorites;
        let segment = |text: String, selected: bool, msg: Message| glass_segment(text, selected, msg, accent);
        let (sort_icon, sort_label) = match self.library_sort {
            LibrarySort::Newest => ("view-sort-descending-symbolic", lang.library_sort_newest()),
            LibrarySort::Oldest => ("view-sort-ascending-symbolic", lang.library_sort_oldest()),
        };

        let tabs = widget::container(
            widget::row::with_capacity(2)
                .spacing(2)
                .push(segment(lang.gallery_tab().to_string(), !in_saved, Message::SelectLibraryFilter(LibraryFilter::All)))
                .push(segment(
                    if tight { lang.gallery_saved_tab().to_string() } else { format!("{} · {}", lang.gallery_saved_tab(), count_favorites) },
                    in_saved,
                    Message::SelectLibraryFilter(LibraryFilter::Favorites),
                )),
        )
        .padding(3)
        .class(style::glass(0.55, style::PILL_RADIUS));

        let mut top_bar = widget::row::with_capacity(8)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(tabs);

        if !in_saved && tight {
            let selected = match self.library_filter {
                LibraryFilter::Live => 1,
                LibraryFilter::Static => 2,
                _ => 0,
            };
            top_bar = top_bar.push(
                widget::container(
                    widget::dropdown(kind_labels(lang), Some(selected), |i| {
                        Message::SelectLibraryFilter(match i {
                            1 => LibraryFilter::Live,
                            2 => LibraryFilter::Static,
                            _ => LibraryFilter::All,
                        })
                    })
                    .width(Length::Fixed(118.0)),
                )
                .padding([2, 6])
                .class(style::field()),
            );
        } else if !in_saved {
            let kinds = widget::container(
                widget::row::with_capacity(3)
                    .spacing(2)
                    .push(segment(
                        counted(lang.library_filter_all(), count_all, narrow),
                        self.library_filter == LibraryFilter::All,
                        Message::SelectLibraryFilter(LibraryFilter::All),
                    ))
                    .push(segment(
                        counted(lang.library_filter_live(), count_live, narrow),
                        self.library_filter == LibraryFilter::Live,
                        Message::SelectLibraryFilter(LibraryFilter::Live),
                    ))
                    .push(segment(
                        counted(lang.library_filter_static(), count_static, narrow),
                        self.library_filter == LibraryFilter::Static,
                        Message::SelectLibraryFilter(LibraryFilter::Static),
                    )),
            )
            .padding(3)
            .class(style::glass(0.55, style::PILL_RADIUS));
            top_bar = top_bar.push(kinds);
        }

        let glass_icon = |icon: &'static str, tip: String, active: bool, msg: Option<Message>| {
            glass_icon(icon, tip, active, msg, accent)
        };

        top_bar = top_bar
            .push(widget::space::horizontal().width(Length::Fixed(4.0)))
            .push(
                widget::container(
                    widget::text_input::search_input(lang.library_search_placeholder(), &self.search_query)
                        .on_input(Message::SearchChanged)
                        .width(Length::Fill),
                )
                .padding(2)
                .width(Length::Fill)
                .max_width(220.0)
                // Opaque, theme-coloured field: typed text stays readable in
                // light and dark themes over any wallpaper.
                .class(style::field()),
            )
            .push(glass_icon(sort_icon, sort_label.to_string(), false, Some(Message::ToggleLibrarySort)))
            .push_maybe((!tight).then(|| {
                glass_icon("folder-open-symbolic", lang.library_open_folder_tip().to_string(), false, Some(Message::OpenWallpapersFolder))
            }))
            .push({
                let mut label = widget::row::with_capacity(2)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::icon::from_name("preferences-desktop-appearance-symbolic").size(16));
                if !narrow {
                    label = label.push(widget::text::body(lang.appearance_title()));
                }
                widget::tooltip(
                    widget::container(
                        widget::button::custom(label)
                            .padding(if narrow { [6, 6] } else { [6, 14] })
                            .class(style::glass_segment(self.appearance_open, accent))
                            .on_press(Message::ToggleAppearancePanel),
                    )
                    .padding(3)
                    .class(style::glass(0.55, style::PILL_RADIUS)),
                    widget::text::caption(lang.appearance_title()),
                    widget::tooltip::Position::Bottom,
                )
            });

        top_bar.into()

    }

    /// Wallpapers shown by the gallery with the current filter and search.
    pub(crate) fn library_items(&self) -> Vec<&crate::scanner::VideoItem> {
        let query = self.search_query.trim().to_lowercase();
        self.videos
            .iter()
            .filter(|v| match self.library_filter {
                LibraryFilter::All => true,
                LibraryFilter::Live => v.is_video,
                LibraryFilter::Static => !v.is_video,
                LibraryFilter::Favorites => self.favorites_set.contains(v.path.to_string_lossy().as_ref()),
            })
            .filter(|v| query.is_empty() || v.name_lower.contains(&query))
            .collect()
    }

    /// The wallpaper being previewed: the one the user picked, else the one
    /// active on the selected display.
    pub(crate) fn library_selected<'a>(
        &self,
        items: &[&'a crate::scanner::VideoItem],
    ) -> Option<&'a crate::scanner::VideoItem> {
        items
            .iter()
            .copied()
            .find(|video| self.library_preview.as_ref() == Some(&video.path))
            .or_else(|| {
                self.config.wallpapers.get(&self.selected_output)
                    .or(self.config.current.as_ref())
                    .and_then(|current| items.iter().copied().find(|video| {
                        video.path.as_path() == std::path::Path::new(current)
                    }))
            })
            .or_else(|| items.first().copied())
    }

    /// Appearance popover: theme, accent, gallery density and reduced motion.
    fn view_appearance_panel(&self, accent: cosmic::iced::Color) -> Element<'_, Message> {
        let lang = self.language;
        let segment = |text: &'static str, selected: bool, msg: Message| {
            widget::button::custom(widget::text::body(text))
                .padding([5, 12])
                .class(style::glass_segment(selected, accent))
                .on_press(msg)
        };
        let segmented = |row: Element<'static, Message>| -> Element<'static, Message> {
            widget::container(row).padding(3).class(style::glass(0.35, style::PILL_RADIUS)).into()
        };
        let line = |label: &'static str, control: Element<'static, Message>| {
            widget::row::with_capacity(3)
                .spacing(12)
                .align_y(Alignment::Center)
                .push(widget::text::body(label).class(style::on_glass_text(0.92)))
                .push(widget::space::horizontal())
                .push(control)
        };

        let t = self.config.ui_theme;
        let theme_row = segmented(
            widget::row::with_capacity(3)
                .spacing(2)
                .push(segment(lang.appearance_theme_light(), t == UiTheme::Light, Message::SelectUiTheme(UiTheme::Light)))
                .push(segment(lang.appearance_theme_dark(), t == UiTheme::Dark, Message::SelectUiTheme(UiTheme::Dark)))
                .push(segment(lang.appearance_theme_system(), t == UiTheme::System, Message::SelectUiTheme(UiTheme::System)))
                .into(),
        );

        let mut swatches = widget::row::with_capacity(UiAccent::ALL.len()).spacing(10).align_y(Alignment::Center);
        for option in UiAccent::ALL {
            swatches = swatches.push(widget::tooltip(
                widget::button::custom(widget::Space::new().width(Length::Fixed(24.0)).height(Length::Fixed(24.0)))
                    .padding(0)
                    .class(style::swatch(style::accent(option), option == self.config.ui_accent))
                    .on_press(Message::SelectUiAccent(option)),
                widget::text::caption(lang.accent_name(option)),
                widget::tooltip::Position::Bottom,
            ));
        }

        let d = self.config.ui_density;
        let density_row = segmented(
            widget::row::with_capacity(2)
                .spacing(2)
                .push(segment(lang.appearance_compact(), d == UiDensity::Compact, Message::SelectUiDensity(UiDensity::Compact)))
                .push(segment(lang.appearance_wide(), d == UiDensity::Wide, Message::SelectUiDensity(UiDensity::Wide)))
                .into(),
        );

        let panel = widget::column::with_capacity(7)
            .spacing(14)
            .push(widget::text::title4(lang.appearance_title()).class(style::on_glass_text(1.0)))
            .push(line(lang.appearance_theme(), theme_row))
            .push(line(lang.appearance_accent(), swatches.into()))
            .push(line(lang.appearance_gallery(), density_row))
            .push(line(
                lang.appearance_reduce_motion(),
                widget::toggler(self.config.reduce_motion).on_toggle(Message::ToggleReduceMotion).into(),
            ))
            .push(line(
                lang.appearance_auto_theme(),
                widget::toggler(self.config.auto_theme).on_toggle(Message::ToggleAutoTheme).into(),
            ));

        widget::container(panel)
            .padding([16, 18])
            .width(Length::Fixed(380.0))
            .class(style::glass(0.84, style::CARD_RADIUS))
            .into()
    }
}

fn glass_segment(text: String, selected: bool, msg: Message, accent: cosmic::iced::Color) -> Element<'static, Message> {
    widget::button::custom(widget::text::body(text))
        .padding([6, 16])
        .class(style::glass_segment(selected, accent))
        .on_press(msg)
        .into()
}

fn glass_icon(
    icon: &'static str,
    tip: String,
    active: bool,
    msg: Option<Message>,
    accent: cosmic::iced::Color,
) -> Element<'static, Message> {
    widget::tooltip(
        widget::button::custom(widget::icon::from_name(icon).size(16))
            .padding(9)
            .class(style::glass_icon(active, accent))
            .on_press_maybe(msg),
        widget::text::caption(tip),
        widget::tooltip::Position::Bottom,
    )
    .into()
}

/// Widget id of the bottom carousel, so keyboard navigation can scroll it.
pub(crate) const CAROUSEL_ID: &str = "tori-gallery-carousel";

/// Thumbnail width, height and gap for each gallery density.
fn carousel_metrics(density: UiDensity) -> (f32, f32, u16) {
    match density {
        UiDensity::Wide => (168.0, 95.0, 12),
        UiDensity::Compact => (116.0, 65.0, 8),
    }
}

/// Horizontal scroll that keeps thumbnail `index` in view, one tile from
/// the left edge.
pub(crate) fn carousel_offset(density: UiDensity, index: usize) -> f32 {
    let (w, _, gap) = carousel_metrics(density);
    // Each tile is the image plus 3 px of button padding on both sides.
    let tile = w + 6.0 + f32::from(gap);
    (index.saturating_sub(1) as f32 * tile).max(0.0)
}

/// Type filter names for the compact dropdown.
fn kind_labels(lang: crate::i18n::Language) -> &'static [&'static str] {
    match lang {
        crate::i18n::Language::Es => &["Todos", "Animados", "Estáticos"],
        crate::i18n::Language::En => &["All", "Live", "Static"],
    }
}

/// "Videos 12" when there is room, "Videos" otherwise.
fn counted(label: &str, count: usize, narrow: bool) -> String {
    if narrow { label.to_string() } else { format!("{label} {count}") }
}

/// Layers the preview, a legibility scrim, the controls and the optional
/// Appearance popover on top of each other.
fn stage<'a>(
    backdrop: Option<Element<'a, Message>>,
    foreground: Element<'a, Message>,
    popover: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let fill = |content: Element<'a, Message>| widget::container(content).width(Length::Fill).height(Length::Fill);
    let mut layers = cosmic::iced::widget::Stack::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(fill(backdrop.unwrap_or_else(|| widget::Space::new().into())).class(style::preview_backdrop()))
        .push(fill(widget::Space::new().into()).class(style::preview_scrim()))
        .push(foreground);
    if let Some(popover) = popover {
        layers = layers.push(
            widget::container(popover)
                .width(Length::Fill)
                .align_x(Horizontal::Right)
                .padding([64, 16, 0, 16]),
        );
    }
    widget::container(layers).width(Length::Fill).height(Length::Fill).clip(true).into()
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
    use super::{carousel_offset, kind_labels, short_name};
    use crate::config::UiDensity;
    use crate::i18n::Language;

    #[test]
    fn labels_are_shortened_without_breaking_unicode() {
        assert_eq!(short_name("luz", 3), "luz");
        assert_eq!(short_name("🌙 atracción", 4), "🌙 a…");
    }

    #[test]
    fn carousel_keeps_previous_tile_visible() {
        assert_eq!(carousel_offset(UiDensity::Wide, 0), 0.0);
        assert_eq!(carousel_offset(UiDensity::Wide, 1), 0.0);
        assert_eq!(carousel_offset(UiDensity::Wide, 3), 2.0 * (168.0 + 6.0 + 12.0));
    }

    #[test]
    fn compact_type_filter_matches_translations() {
        for lang in [Language::Es, Language::En] {
            assert_eq!(
                kind_labels(lang),
                &[lang.library_filter_all(), lang.library_filter_live(), lang.library_filter_static()]
            );
        }
    }
}
