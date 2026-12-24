#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) Praneeth Reddy
# Packages RivoOffice for Linux as .tar.gz, .deb (Ubuntu/Debian), and .rpm (Fedora/RHEL).
set -euo pipefail
cd "$(dirname "$0")/../.."

VERSION="${RIVO_VERSION:-0.8.13}"
ARCH="${RIVO_ARCH:-amd64}"
RPM_ARCH="${RIVO_RPM_ARCH:-x86_64}"
DIST="target/dist"
STAGE="$DIST/rivooffice-${VERSION}-linux"
mkdir -p "$DIST"
rm -rf "$STAGE"

# Stage filesystem layout
mkdir -p "$STAGE/usr/bin" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/metainfo" \
         "$STAGE/usr/share/doc/rivooffice" \
         "$STAGE/usr/share/icons/hicolor/scalable/apps"

install -m755 target/release/rivooffice "$STAGE/usr/bin/rivooffice"
install -m755 target/release/rivooffice-mcp "$STAGE/usr/bin/rivooffice-mcp"
install -m644 crates/rivo-office-app/linux/rivooffice.desktop "$STAGE/usr/share/applications/rivooffice.desktop"
install -m644 crates/rivo-office-app/linux/com.praneeth.rivooffice.metainfo.xml "$STAGE/usr/share/metainfo/com.praneeth.rivooffice.metainfo.xml"
install -m644 build/icons/rivooffice.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/rivooffice.svg"
for sz in 16 24 32 48 64 128 256 512; do
  mkdir -p "$STAGE/usr/share/icons/hicolor/${sz}x${sz}/apps"
  install -m644 "build/icons/${sz}x${sz}.png" "$STAGE/usr/share/icons/hicolor/${sz}x${sz}/apps/rivooffice.png"
done
install -m644 LICENSE NOTICE README.md "$STAGE/usr/share/doc/rivooffice/"

# 1. Portable tar.gz
tar -C "$DIST" -czf "$DIST/RivoOffice-${VERSION}-Linux-x86_64.tar.gz" "rivooffice-${VERSION}-linux"
echo "Created $DIST/RivoOffice-${VERSION}-Linux-x86_64.tar.gz"

# 2. Debian .deb
if command -v dpkg-deb >/dev/null 2>&1; then
  mkdir -p "$STAGE/DEBIAN"
  cat > "$STAGE/DEBIAN/control" <<EOF
Package: rivooffice
Version: ${VERSION}
Section: office
Priority: optional
Architecture: ${ARCH}
Maintainer: Praneeth Reddy <https://github.com/praneethilluru/RivoOffice>
Description: Fast, original Rust + GPU-accelerated office suite.
 Open, repair, normalize, and edit Word, Excel, PowerPoint, ODF, RTF, CSV, and PDF files.
EOF
  dpkg-deb --build "$STAGE" "$DIST/RivoOffice-${VERSION}-Linux-${ARCH}.deb"
  echo "Created $DIST/RivoOffice-${VERSION}-Linux-${ARCH}.deb"
fi

# 3. RPM package (Fedora/RHEL)
if command -v rpmbuild >/dev/null 2>&1; then
  TOP="$DIST/rpmbuild"
  mkdir -p "$TOP"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
  cat > "$TOP/SPECS/rivooffice.spec" <<EOF
Name:           rivooffice
Version:        ${VERSION}
Release:        1%{?dist}
Summary:        Fast, original Rust + GPU-accelerated office suite
License:        AGPL-3.0-only
URL:            https://github.com/praneethilluru/RivoOffice

%description
RivoOffice by Praneeth Reddy — Word, Excel, PowerPoint, ODF, CSV, RTF, and PDF.

%install
cp -a $(pwd)/${STAGE}/usr %{buildroot}/

%files
/usr/bin/rivooffice
/usr/bin/rivooffice-mcp
/usr/share/applications/rivooffice.desktop
/usr/share/metainfo/com.praneeth.rivooffice.metainfo.xml
/usr/share/icons/hicolor/*/apps/rivooffice.*
/usr/share/doc/rivooffice/*
EOF
  rpmbuild --define "_topdir $(pwd)/$TOP" --target "${RPM_ARCH}" -bb "$TOP/SPECS/rivooffice.spec"
  cp "$TOP/RPMS/${RPM_ARCH}"/*.rpm "$DIST/" || true
fi
