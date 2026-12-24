# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) Praneeth Reddy
#
# The Nix flake of RivoOffice, kept by Praneeth Reddy and built by GitHub Actions
# (.github/workflows/nix.yml). It builds RivoOffice from this source tree, so the
# version is the one the tag carries: crates/build-version.txt (the Linux line).
#
#   nix run "git+https://github.com/praneethilluru/RivoOffice?ref=refs/tags/v0.8.10"
#   nix build "git+https://github.com/praneethilluru/RivoOffice?ref=refs/tags/v0.8.10"
#
# Use the git+https form, not github:, because the GPUI forks are git submodules
# and only a git fetch gets them (inputs.self.submodules below).
{
  description = "RivoOffice, an office suite for documents, spreadsheets and presentations";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The forks under forks/ are git submodules.
    self.submodules = true;
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # crates/build-version.txt: "<platform>\t<version>" lines; the Linux one.
      versionLine = nixpkgs.lib.findFirst (nixpkgs.lib.hasPrefix "Linux") null (
        nixpkgs.lib.splitString "\n" (builtins.readFile ./crates/build-version.txt)
      );
      version = nixpkgs.lib.removeSuffix "\r" (nixpkgs.lib.last (nixpkgs.lib.splitString "\t" versionLine));
    in
    {
      packages = forAllSystems (pkgs: rec {
        rivooffice = pkgs.callPackage ./package.nix { inherit version; src = self; };
        default = rivooffice;
      });

      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.rivooffice}/bin/RivoOffice";
          meta.description = "RivoOffice";
        };
      });

      overlays.default = final: _prev: {
        rivooffice = final.callPackage ./package.nix { inherit version; src = self; };
      };

      formatter = forAllSystems (pkgs: pkgs.nixfmt-tree);
    };
}
