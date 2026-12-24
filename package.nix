# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) Praneeth Reddy
#
# The package of RivoOffice for flake.nix. Based on the package that masanork
# proposed for nixpkgs (github.com/NixOS/nixpkgs/pull/591630, issue #269).
{
  lib,
  rustPlatform,
  pkg-config,
  makeWrapper,
  fontconfig,
  freetype,
  libxcb,
  libxkbcommon,
  vulkan-loader,
  wayland,
  libglvnd,
  version,
  src,
}:

rustPlatform.buildRustPackage {
  pname = "rivooffice";
  inherit version src;

  # The GPUI forks are path dependencies (forks/), so every package of the
  # lock file is from crates.io and no output hash is needed.
  cargoLock.lockFile = ./Cargo.lock;

  cargoBuildFlags = [
    "-p"
    "rivo-office-app"
  ];
  # The tests (scenarios) read documents that are not in the public tree.
  doCheck = false;

  nativeBuildInputs = [
    pkg-config
    makeWrapper
  ];
  buildInputs = [
    fontconfig
    freetype
    libxcb
    libxkbcommon
    wayland
  ];

  # The distribution's profile (scripts/dist-profile.sh).
  env = {
    CARGO_PROFILE_RELEASE_INCREMENTAL = "false";
    CARGO_PROFILE_RELEASE_LTO = "false";
  };

  postInstall = ''
    install -Dm644 crates/rivo-office-app/linux/rivooffice.desktop \
      "$out/share/applications/rivooffice.desktop"
    install -Dm644 crates/rivo-office-app/linux/com.praneeth.rivooffice.metainfo.xml \
      "$out/share/metainfo/com.praneeth.rivooffice.metainfo.xml"
    for size in 16 24 32 48 256; do
      install -Dm644 "crates/rivo-office-shell/logo/png/ico/rivooffice_icon_win_''${size}px_transparent.png" \
        "$out/share/icons/hicolor/''${size}x''${size}/apps/rivooffice.png"
    done
    install -Dm644 -t "$out/share/RivoOffice/artborders" \
      crates/rivo-formats/data/artborders/{OfficeOpenXML-WordprocessingMLArtBorders.zip,ECMA-NOTICE.txt}
    install -Dm644 -t "$out/share/doc/RivoOffice" LICENSE NOTICE LICENSE
    install -Dm644 crates/rivo-office-app/linux/license.md "$out/share/doc/RivoOffice/third-party-licenses.md"
    install -Dm644 crates/rivo-office-render/fonts/carlito/OFL.txt "$out/share/doc/RivoOffice/Carlito-OFL.txt"
    wrapProgram "$out/bin/RivoOffice" \
      --prefix LD_LIBRARY_PATH : "${
        lib.makeLibraryPath [
          libglvnd
          vulkan-loader
          wayland
        ]
      }"
  '';

  meta = {
    description = "Office suite for documents, spreadsheets, and presentations";
    homepage = "https://github.com/praneethilluru/RivoOffice";
    license = lib.licenses.agpl3Only;
    mainProgram = "RivoOffice";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
    ];
  };
}
