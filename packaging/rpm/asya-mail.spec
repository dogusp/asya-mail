# The .rpm for Fedora 45 and later: Asya Mail built with Fedora's own Qt, which Fedora repairs, Qt WebEngine
# included. Built by packaging/build-packages.sh, which gives `app_version` and `commit_time`, has fetched Cargo's
# packages, each checked against Cargo.lock, and has built our own OpenSSL (`openssl`, `openssl_version`).
#
# Qt marks a part of what Asya Mail is linked to as belonging to one minor version (Qt_6.12_PRIVATE_API), so rpm
# installs it with that one only: when Fedora moves on, the package is built again. openSUSE names that part
# otherwise, so this package does not install there.

%global app_id io.github.dogusp.asya-mail
# Cargo's release build has no debug information to split off.
%global debug_package %{nil}

Name:           asya-mail
Version:        %{app_version}
Release:        1%{?dist}
Summary:        Mail, calendar and contacts

# Asya Mail itself, and the Ubuntu Sans fonts. The licences of what is linked in are listed by the program:
# Settings, About.
License:        GPL-3.0-or-later AND Ubuntu-font-1.0
URL:            https://github.com/dogusp/asya-mail
Source0:        asya-mail.tar

ExclusiveArch:  x86_64
BuildRequires:  desktop-file-utils
BuildRequires:  gcc-c++
BuildRequires:  appstream
BuildRequires:  qt6-qtbase-devel >= 6.12
BuildRequires:  qt6-qtdeclarative-devel >= 6.12
BuildRequires:  qt6-qtwebengine-devel

# Linked into asya-mail-seal and into nothing else (packaging/openssl/README.md says why it is not Fedora's).
Provides:       bundled(openssl) = %{openssl_version}

# Loaded by their names, so rpm does not find them itself: the QML modules, the engine's own, and the
# plugin that draws the icons.
Requires:       qt6-qtdeclarative%{?_isa}
Requires:       qt6-qtwebengine%{?_isa}
Requires:       qt6-qtsvg%{?_isa}
Requires:       hicolor-icon-theme
# What a server's certificate is checked against.
Requires:       ca-certificates
Requires:       tzdata
# Checks the spelling with the dictionaries that are installed.
Recommends:     hunspell-en

%description
A native mail client for Linux, written in Rust with a Qt Quick interface. It
looks and works the same on every desktop, on Wayland and on X11. It works with
Microsoft 365 and Outlook.com, Gmail and Google Workspace, Yahoo, iCloud,
Fastmail, and any other server with IMAP and SMTP.

Asya Mail talks to your mail provider directly: no server of ours, no
telemetry, no ads. Your sign-in stays in your system's keyring. Formatted mail
is cleaned before it is shown, and shown inside a sandbox.

%prep
%autosetup -c

%build
export QMAKE=%{_bindir}/qmake6 CARGO_NET_OFFLINE=true
export RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$CARGO_HOME=cargo"
cargo build --release --locked -p asya-mail
# The two programs without rights that Asya Mail starts for signed and encrypted mail and for Outlook's files. Each
# by itself: what one of them needs is not switched on in another.
cargo build --release --locked -p asya-mail-pst-helper --bin asya-mail-pst
packaging/openssl/helper.sh %{openssl} build --release --locked --bin asya-mail-seal

%install
# Asya Mail looks for the other two in its own folder.
for program in asya-mail asya-mail-pst asya-mail-seal; do
  install -Dsm755 "$CARGO_TARGET_DIR/release/$program" -t %{buildroot}%{_bindir}
done
install -Dm644 packaging/flatpak/%{app_id}.desktop -t %{buildroot}%{_datadir}/applications
install -Dm644 packaging/flatpak/%{app_id}.metainfo.xml -t %{buildroot}%{_metainfodir}
install -Dm644 packaging/flatpak/%{app_id}.svg -t %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
# Inside the program for the interface; here for the engine's page process, which finds fonts through
# fontconfig only.
install -Dm644 app/resources/fonts/*.ttf -t %{buildroot}%{_datadir}/fonts/asya-mail
# Which package this copy came with (packaging/deb/build.sh).
mkdir -p %{buildroot}%{_datadir}/asya-mail
echo rpm > %{buildroot}%{_datadir}/asya-mail/package
cp app/resources/fonts/LICENCE.txt UBUNTU-FONT-LICENCE.txt
cp %{openssl}/LICENSE.txt OPENSSL-LICENCE.txt

%check
%{packaging}/check-release-binary.sh %{buildroot}%{_bindir}/asya-mail{,-pst,-seal}
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstreamcli validate --no-net %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml

# Mail, settings and sign-ins are the user's: nothing here touches them when the package goes.

%files
%license LICENSE UBUNTU-FONT-LICENCE.txt OPENSSL-LICENCE.txt
%doc CHANGELOG.md docs/GUIDE.md
%{_bindir}/asya-mail
%{_bindir}/asya-mail-pst
%{_bindir}/asya-mail-seal
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg
%{_datadir}/fonts/asya-mail/
%{_datadir}/asya-mail/

%changelog
* %(LC_ALL=C date --utc --date=@%{commit_time} "+%%a %%b %%d %%Y") dogusp <dogusp@users.noreply.github.com> - %{app_version}-1
- What is new in this version: /usr/share/doc/asya-mail/CHANGELOG.md
