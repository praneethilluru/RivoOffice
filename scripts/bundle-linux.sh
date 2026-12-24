#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) Praneeth Reddy
# Build the Linux version as an AppImage,
# target/dist/RivoOffice-<version>-Linux.AppImage, with its SHA-256 beside it
# (.sha256, which the automatic update checks).
#
#   scripts/bundle-linux.sh            debug build
#   scripts/bundle-linux.sh --release  release build
#
# The AppImage is RivoOffice's own runtime (crates/rivo-appimage: no FUSE,
# no libfuse, which is LGPL) with the AppDir after it as a SquashFS image:
#
#   AppRun -> usr/bin/RivoOffice
#   rivooffice.desktop, rivooffice.png, .DirIcon   (what AppImage tools read)
#   usr/bin/RivoOffice
#   usr/share/icons/hicolor/<n>x<n>/apps/rivooffice.png   (Windows' icon without its plate)
#   usr/share/RivoOffice/artborders/   (ECMA-376's art borders, unmodified, with its notice)
#   usr/share/doc/RivoOffice/          (RivoOffice's licences, the third-party ones)
#
# Built on the oldest Linux it is to run on (glibc is linked dynamically):
# built on Ubuntu 20.04 it needs glibc 2.30, so Ubuntu 20.04, Debian 11 and later.
set -euo pipefail
cd "$(dirname "$0")/.."
# The distribution keeps the release defaults (no incremental, default LTO); Cargo.toml's release profile is for development.
source scripts/dist-profile.sh

PROFILE=debug
FLAGS=()
if [[ "${1:-}" == "--release" ]]; then PROFILE=release; FLAGS=(--release); fi

# The paths of this machine are not to go into the executables (see
# scripts/bundle-macos.sh), in a target directory of their own.
REMAP="--remap-path-prefix=$HOME/.cargo/registry/src=crates.io --remap-path-prefix=$HOME/.cargo/git/checkouts=git --remap-path-prefix=$HOME/.rustup=rustup --remap-path-prefix=$(pwd)=."
RUSTFLAGS="$REMAP" CARGO_TARGET_DIR=target/dist cargo build ${FLAGS[@]+"${FLAGS[@]}"} --locked -p rivo-office-app -p rivo-appimage

VERSION=$(awk -F'\t' '$1 == "Linux" { sub(/\r$/, "", $2); print $2 }' crates/build-version.txt)
[[ -n $VERSION ]] || { echo "build-version.txt has no Linux line" >&2; exit 1; }

APPDIR=target/dist/linux/AppDir
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/doc/RivoOffice" "$APPDIR/usr/share/RivoOffice/artborders"
# Without the symbols (half of the file): panics still name their place.
strip -o "$APPDIR/usr/bin/RivoOffice" "target/dist/$PROFILE/RivoOffice"
ln -s usr/bin/RivoOffice "$APPDIR/AppRun"

cp crates/rivo-office-app/linux/rivooffice.desktop "$APPDIR/rivooffice.desktop"
cp crates/rivo-office-app/linux/rivooffice.desktop "$APPDIR/usr/share/applications/rivooffice.desktop"
# The types the shared MIME database does not know (K0185: made from the same list as the .desktop file's MimeType).
mkdir -p "$APPDIR/usr/share/mime/packages"
cp crates/rivo-office-app/linux/com.praneeth.rivooffice.mime.xml "$APPDIR/usr/share/mime/packages/rivooffice.xml"
ICONS=crates/rivo-office-shell/logo/png/ico
for size in 16 24 32 48 256; do
	mkdir -p "$APPDIR/usr/share/icons/hicolor/${size}x${size}/apps"
	cp "$ICONS/rivooffice_icon_win_${size}px_transparent.png" "$APPDIR/usr/share/icons/hicolor/${size}x${size}/apps/rivooffice.png"
done
cp "$ICONS/rivooffice_icon_win_256px_transparent.png" "$APPDIR/rivooffice.png"

# The icons of the files RivoOffice opens (K0048): the blue document, green spreadsheet and orange presentation icons, in hicolor's
# mimetypes, named by the MIME type (a "/" is a "-"), for each type the .desktop file lists (made by scripts/gen-doc-icons.py).
mime_icons() {
	local kind=$1; shift
	local mime size
	for mime in "$@"; do
		for size in 16 32 48 64 128 256 512; do
			mkdir -p "$APPDIR/usr/share/icons/hicolor/${size}x${size}/mimetypes"
			cp "crates/rivo-office-app/icons/doc/$kind/${size}.png" "$APPDIR/usr/share/icons/hicolor/${size}x${size}/mimetypes/${mime//\//-}.png"
		done
	done
}
mime_icons document application/vnd.openxmlformats-officedocument.wordprocessingml.document application/vnd.ms-word.document.macroEnabled.12 \
	application/vnd.openxmlformats-officedocument.wordprocessingml.template application/vnd.ms-word.template.macroEnabled.12 application/msword application/vnd.oasis.opendocument.text application/vnd.oasis.opendocument.text-template
mime_icons spreadsheet application/vnd.openxmlformats-officedocument.spreadsheetml.sheet application/vnd.ms-excel.sheet.macroEnabled.12 application/vnd.ms-excel.sheet.binary.macroEnabled.12 \
	application/vnd.openxmlformats-officedocument.spreadsheetml.template application/vnd.ms-excel.template.macroEnabled.12 application/vnd.ms-excel \
	application/vnd.oasis.opendocument.spreadsheet application/vnd.oasis.opendocument.spreadsheet-template text/csv text/tab-separated-values
mime_icons presentation application/vnd.openxmlformats-officedocument.presentationml.presentation application/vnd.ms-powerpoint.presentation.macroEnabled.12 \
	application/vnd.openxmlformats-officedocument.presentationml.slideshow application/vnd.ms-powerpoint.slideshow.macroEnabled.12 \
	application/vnd.openxmlformats-officedocument.presentationml.template application/vnd.ms-powerpoint.template.macroEnabled.12 application/vnd.ms-powerpoint \
	application/vnd.oasis.opendocument.presentation application/vnd.oasis.opendocument.presentation-template
ln -s rivooffice.png "$APPDIR/.DirIcon"

# The pictures of Word's art page borders, read when a document uses one.
cp crates/rivo-formats/data/artborders/OfficeOpenXML-WordprocessingMLArtBorders.zip crates/rivo-formats/data/artborders/ECMA-NOTICE.txt "$APPDIR/usr/share/RivoOffice/artborders/"

# RivoOffice's licences, and the third-party components in the AppImage (its
# runtime's too) with the notices their licences ask for, made afresh from
# the dependencies; Carlito's licence on its own (OFL-1.1 asks for it with the font).
python3 scripts/gen-web-licenses.py linux
DOC="$APPDIR/usr/share/doc/RivoOffice"
# The licence files are in publish/ here, at the top in the public repository (GitHub).
LIC=publish; [[ -f $LIC/LICENSE ]] || LIC=.
cp "$LIC/LICENSE" "$DOC/LICENSE"
cp "$LIC/LICENSE" "$DOC/LICENSE"
[[ -f $LIC/NOTICE ]] && cp "$LIC/NOTICE" "$DOC/NOTICE"
cp crates/rivo-office-app/linux/license.md "$DOC/third-party-licenses.md"
cp crates/rivo-office-render/fonts/carlito/OFL.txt "$DOC/Carlito-OFL.txt"

OUT="target/dist/RivoOffice-$VERSION-Linux.AppImage"
rm -f "$OUT"
# The runtime is stripped too: nothing may follow its ELF part (the image is found there).
strip -o target/dist/linux/runtime "target/dist/$PROFILE/rivo-appimage-runtime"
if [[ "${USE_APPIMAGETOOL:-0}" == "1" ]] && command -v appimagetool >/dev/null 2>&1; then
	ARCH=x86_64 appimagetool --runtime-file target/dist/linux/runtime "$APPDIR" "$OUT"
else
	"target/dist/$PROFILE/rivo-appimage-pack" target/dist/linux/runtime "$APPDIR" "$OUT"
fi
(cd target/dist && sha256sum "$(basename "$OUT")" > "$(basename "$OUT").sha256")
ls -l "$OUT"
cat "$OUT.sha256"
