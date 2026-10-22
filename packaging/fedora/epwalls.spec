Name:           flux
Version:        2.0.0
Release:        1%{?dist}
Summary:        Live wallpaper manager for every Linux desktop

License:        GPL-3.0-or-later
URL:            https://github.com/Galaxy3p1c/Flux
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
Flux is a live wallpaper manager for Linux desktops. It plays videos and
static wallpapers on COSMIC, KDE Plasma 6, Hyprland, Sway and any Wayland
compositor exposing zwlr_layer_shell_v1 (through mpvpaper). On X11 it can use
xwinwrap + mpv, and on desktops without live wallpaper support it falls back to
native static wallpaper setters (GNOME, Xfce, Cinnamon, MATE, LXQt, swaybg).

%prep
%autosetup -n Flux-%{version}

%build
cargo build --release

%install
install -Dm755 target/release/flux %{buildroot}%{_bindir}/flux
install -Dm644 resources/io.github.flux.Flux.desktop \
    %{buildroot}%{_datadir}/applications/io.github.flux.Flux.desktop
install -Dm644 resources/icons/hicolor/scalable/apps/io.github.flux.Flux.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.flux.Flux.svg
install -Dm644 resources/io.github.flux.Flux.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/io.github.flux.Flux.metainfo.xml
install -Dm644 LICENSE %{buildroot}%{_licensedir}/flux/LICENSE

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.flux.Flux.desktop
appstream-util validate-relax --nonet \
    %{buildroot}%{_datadir}/metainfo/io.github.flux.Flux.metainfo.xml

%post
update-desktop-database &> /dev/null || :
gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &> /dev/null || :

%postun
update-desktop-database &> /dev/null || :
gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &> /dev/null || :

%files
%license LICENSE
%{_bindir}/flux
%{_datadir}/applications/io.github.flux.Flux.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.flux.Flux.svg
%{_datadir}/metainfo/io.github.flux.Flux.metainfo.xml

%changelog
* Wed Oct 21 2026 Flux contributors <galaxy3p1c@users.noreply.github.com> - 2.0.0-1
- Fork of Aura with multi-desktop support (COSMIC, KDE, GNOME, wlroots, X11)
- Runtime layer-shell detection, xwinwrap backend and static fallbacks
- KDE/GNOME theming and automatic migration from ~/.config/aura
