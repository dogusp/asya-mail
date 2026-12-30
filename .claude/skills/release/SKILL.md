---
name: release
description: How Asya Mail is versioned, built in CI and released: GitHub Actions on Linux, the Flatpak, changelog, tags. Read before changing CI or cutting a release.
---

# CI and releases

## CI (`.github/workflows/ci.yml`)
- Triggers: every push to `main`; never a pull request (the owner, 2026-12-30).
- Linux (Windows and macOS have `ports.yml`, started by hand and by changes to itself): install Qt (pinned version) and Rust, then
  `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, and the QML tests
  under a headless display (`QT_QPA_PLATFORM=offscreen`).
- `cargo deny check` (advisories, licences: all GPL-3.0 compatible, bans) on Linux.
- A Flatpak build on Linux.
- Cache cargo and Qt downloads. CI must be green; a red CI is fixed before anything else.

## Who releases
Only the owner decides when a release goes out, after testing the build on real accounts. Without
their word: no `vX.Y.Z` tag, no GitHub release, nothing published. Everything else in this file can
be prepared in advance.

## Trying a release (the owner's permanent rule, 2026-12-26)
Before the draft is published, with the very files of the draft, and again with what the release page gives:
- **Windows:** the virtual machine `asya-mail-win` (`virsh -c qemu:///session`), a Windows Server 2025 of Asya Mail's own, never one of another
  project. Go back to its snapshot `clean`, install the `.exe` as a user does, start it, add a made-up account, look at mail, calendar,
  settings, light and dark, close it, start it again, remove it. Look at it with your own eyes (`virsh screenshot`).
- **The owner's computer:** the Fedora package or the Flatpak, beside the owner's real data, which stays as it is.
- On all three, open a saved `.eml` with formatted mail in the installed program: it starts the web engine, which a build without its parts or its
  manifest can't do, and no unit test notices.
- What was seen is written into the release's notes to the owner, and what could not be tried is named in the release notes.
- The machine lies in `~/.local/share/libvirt/images/my-mail-win/`, with its hands and eyes: `w.sh '<PowerShell>'` (over ssh), `ui.sh <program>`
  (starts it on the desktop), `vm.py click x y [double] | key KEY_… | type … | shot file.png`. Mark the package as a download first
  (`Zone.Identifier`), or Windows doesn't warn as it warns the user.
- **It has no Visual C++ runtime, and must never get one:** on 2026-12-26 it showed that the locked-in helpers did not start on a fresh Windows,
  which GitHub's machines can't show.
- The machine's Windows is an evaluation of 180 days: when it ends, it is installed anew.

## Versions
- Semantic Versioning, one version for the workspace. `CHANGELOG.md` in Keep a Changelog form:
  user-facing words, `Unreleased` on top.
- Release: move `Unreleased` under the new version and date, bump `Cargo.toml`, commit
  "Release X.Y.Z: <headline>", tag `vX.Y.Z`, push, create the GitHub release with that changelog
  section as notes, attach the packages and their SHA-256 checksums.

## Packages
- Linux: Flatpak (`packaging/flatpak/`; from GitHub, **never submitted to Flathub**: it accepts no manifest made with AI help), AppImage, `.deb`, `.rpm`.
- Windows (`.exe`, no `.msi`) and macOS (`.dmg`). No app stores and no paid signing (the owner,
  2026-12-23): the guide says how to allow the app once. Checksums for every file.
- Windows' and macOS' are built and tried by `ports.yml` (`packaging/windows`, `packaging/macos`), which `release.yml` calls for them.
- `.deb`, AppImage and `.rpm`: `packaging/build-packages.sh`, then `packaging/test-packages.sh` (clean systems in
  containers) and `packaging/collect-sources.sh` (Qt's source, which has to be published beside them).
  DEVELOPMENT.md, "Packages", has the rest, with what only a virtual machine can show (AppArmor on Ubuntu).
- **The `.deb` and the AppImage carry Qt WebEngine**: every security release of it is followed by one of ours within
  days. New versions go into `packaging/bundle/qt.txt` and `packaging/sources.txt` together.
- The package for macOS is built on the owner's Mac (variable `OWN_MACHINES`; DEVELOPMENT.md, "Our own machines"): start its agent before the run, stop
  it after.
- `release.yml` builds and tries all of them from the tag and drafts the release; it publishes nothing.
- **Try it before the tag:** `gh workflow run release.yml --ref main` does the same for a commit, without a draft; its files are an artifact for 3 days.
- `packaging/assemble-release.sh` decides which files a release has. A new package is added there, in its test and in DEVELOPMENT.md, "Releases".
