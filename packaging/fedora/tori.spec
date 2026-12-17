Name:           tori
Version:        2.0.0
Release:        1%{?dist}
Summary:        Live wallpaper manager for every Linux desktop

License:        GPL-3.0-or-later
URL:            https://github.com/Galaxy3p1c/Flex-Live-wallpapers
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  make
BuildRequires:  pkgconf-pkg-config
BuildRequires:  libxkbcommon-devel
BuildRequires:  wayland-devel
BuildRequires:  wayland-protocols-devel
BuildRequires:  fontconfig-devel
BuildRequires:  freetype-devel
BuildRequires:  mesa-libEGL-devel
BuildRequires:  libX11-devel
BuildRequires:  libXext-devel
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

Requires:       ffmpeg-free
Recommends:     mpv-libs
Recommends:     plasma-apply-wallpaperimage
Recommends:     xwinwrap

%description
Tori is a live wallpaper manager for Linux desktops. It plays videos and
static wallpapers on COSMIC, KDE Plasma 6, Hyprland, Sway and any Wayland
compositor exposing zwlr_layer_shell_v1 (through mpvpaper). On X11 it can use
xwinwrap + mpv, and on desktops without live wallpaper support it falls back to
native static wallpaper setters (GNOME, Xfce, Cinnamon, MATE, LXQt, swaybg).

%prep
%autosetup -n Flex-Live-wallpapers-%{version}

%build
cargo build --release

%install
install -Dm755 target/release/tori %{buildroot}%{_bindir}/tori
install -Dm644 resources/io.github.tori.Tori.desktop \
    %{buildroot}%{_datadir}/applications/io.github.tori.Tori.desktop
for icon in resources/icons/hicolor/*/apps/io.github.tori.Tori.*; do
    install -Dm644 "$icon" "%{buildroot}%{_datadir}/icons/hicolor/${icon#resources/icons/hicolor/}"
done
install -Dm644 resources/io.github.tori.Tori.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/io.github.tori.Tori.metainfo.xml
install -Dm644 LICENSE %{buildroot}%{_licensedir}/tori/LICENSE

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.tori.Tori.desktop
appstream-util validate-relax --nonet \
    %{buildroot}%{_datadir}/metainfo/io.github.tori.Tori.metainfo.xml

%post
update-desktop-database &> /dev/null || :
gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &> /dev/null || :

%postun
update-desktop-database &> /dev/null || :
gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &> /dev/null || :

%files
%license LICENSE
%{_bindir}/tori
%{_datadir}/applications/io.github.tori.Tori.desktop
%{_datadir}/icons/hicolor/*/apps/io.github.tori.Tori.*
%{_datadir}/metainfo/io.github.tori.Tori.metainfo.xml

%changelog
* Wed Oct 21 2026 Tori contributors <galaxy3p1c@users.noreply.github.com> - 2.0.0-1
- Fork of Aura with multi-desktop support (COSMIC, KDE, GNOME, wlroots, X11)
- Runtime layer-shell detection, xwinwrap backend and static fallbacks
- KDE/GNOME theming and automatic migration from ~/.config/aura
