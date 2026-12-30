#!/bin/bash
# Installs, starts, reads mail with and removes Asya Mail on a Mac.
#
#   packaging/macos/test.sh <folder of build.sh, with its tests> <folder for logs and pictures>
#
# It uses the user's own folders and login keychain, so it runs only on a machine that is thrown away afterwards, with
# ASYA_MAIL_THROWAWAY_MACHINE=yes. It refuses one where Asya Mail is already. macOS asks about a downloaded program because
# the browser marks it; nothing marks it here, so that question is not part of this test.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/tell-errors.sh
source "$here/../tell-errors.sh"
[[ ${ASYA_MAIL_THROWAWAY_MACHINE:-} == yes ]] || { echo "error: see the top of $0" >&2; exit 2; }
packages=$(cd "$1" && pwd)
mkdir -p "$2"
kept=$(cd "$2" && pwd)
app='/Applications/Asya Mail.app'
programs=$app/Contents/MacOS
data="$HOME/Library/Application Support/asya-mail"
say() { printf '\n== %s\n' "$*"; }

[[ ! -e $data && ! -e $app ]] || { echo "error: asya-mail is here already" >&2; exit 1; }
(cd "$packages" && shasum -a 256 --check SHA256SUMS)

say "installs"
mount=$(mktemp -d)
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$packages"/asya-mail-*.dmg
[[ $(readlink "$mount/Applications") == /Applications ]]
ditto "$mount/Asya Mail.app" "$app"
hdiutil detach "$mount"
codesign --verify --deep --strict --verbose=2 "$app"
"$here/../check-release-binary.sh" "$programs"/asya-mail{,-pst,-seal}
for name in asya-mail asya-mail-pst asya-mail-seal; do
  lipo "$programs/$name" -verify_arch arm64 x86_64
done
for program in "$programs"/asya-mail{,-pst,-seal} \
  "$app/Contents/Frameworks/QtWebEngineCore.framework/Versions/A/Helpers/QtWebEngineProcess.app"; do
  signature=$(codesign --display --verbose=2 "$program" 2>&1)
  grep -q 'flags=.*runtime' <<< "$signature" || { echo "error: $program is not in the hardened runtime" >&2; exit 1; }
done
# What a user is told of it. Without a paid certificate the right answer is "rejected".
spctl --assess --type execute --verbose "$app" 2>&1 | tee "$kept/gatekeeper.txt" || true

# Nothing of the machine that built it.
unset QT QMAKE
say "starts and closes"
version=$("$programs/asya-mail" --version)
echo "$version"
[[ $version == Asya\ Mail\ * ]]
"$here/../tests/start-installed.sh" "$programs/asya-mail" "$kept"
test -d "$data"

say "the two programs without rights are found beside asya-mail, are locked in and work"
for one in pst seal; do
  cp "$packages/tests/${one}_installed" "$programs/"
  "$programs/${one}_installed"
done

say "signs in, reads a formatted message and closes, with the package's Qt"
# The test build takes the program's place; it signs in at the stand-in for Microsoft. It starts with nothing, so what the
# start above made goes: at the top this script saw that there was nothing before.
rm -r "${HOME:?}/Library/Application Support/asya-mail"
# A new file: macOS keeps what it knows of a signature with the old one, and ends what does not fit.
rm "${programs:?}/asya-mail"
cp "$packages/tests/asya-mail" "$packages/tests/tour" "$programs/"
ASYA_MAIL_TOUR_PROGRAM=$programs/asya-mail ASYA_MAIL_TOUR_FOLDER=$kept "$programs/tour" --nocapture

say "needs its one exception from the hardened runtime"
# It is about what macOS itself enforces, on both kinds of Mac (asya-mail.entitlements). Where System Integrity Protection is off, a start
# without the exception shows nothing about a user's Mac, where it is on.
protection=$(csrutil status)
echo "$protection"
cp "$packages/tests/asya-mail-without" "$programs/"
if ! "$programs/asya-mail-without" --version 2> "$kept/without.txt"; then
  grep -i 'team id\|code signature' "$kept/without.txt"
elif [[ $protection == *": enabled."* ]]; then
  echo "error: it starts without the exception too: take it out of asya-mail.entitlements" >&2
  exit 1
else
  echo "not shown: this machine starts it without the exception, and does not protect itself as a user's does"
fi

say "is removed, and the mail stays"
rm -r '/Applications/Asya Mail.app'
test -s "$data/mail.db"
echo "the user's mail is still there"
