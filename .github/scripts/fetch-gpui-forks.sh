#!/usr/bin/env bash
# Fetches the exact pinned Apache-2.0 GPUI fork commits required by Cargo.toml [patch.crates-io].
set -euo pipefail

mkdir -p forks

fetch_fork() {
  local name="$1"
  local sha="$2"
  if [ -f "forks/${name}/Cargo.toml" ]; then
    echo "[ok] forks/${name} already present"
    return 0
  fi
  echo "[fetch] ${name} @ ${sha}"
  rm -rf "forks/${name}"
  mkdir -p "forks/${name}"
  curl -fsSL "https://codeload.github.com/ibisjp/${name}/tar.gz/${sha}" | tar -xz --strip-components=1 -C "forks/${name}"
}

fetch_fork "gpui-base"        "25216199b35b1c5abb4156ff118110dbde629a2f"
fetch_fork "gpui-component"   "710e2e046fdb4b4cfa8ed9241a774fbae743beac"
fetch_fork "gpui-pre"         "c0bd0af2e2a8d71a9c72430d7c281ebc0fcaf146"
fetch_fork "gpui-pre-apple"   "7d32dc84f15aa6f36ad66a847f6b0785b79e91ee"
fetch_fork "gpui-pre-linux"   "f57467f57345974624227589a97b5c63a5b4a026"
fetch_fork "gpui-pre-macos"   "1b95bff1d29af0a6d6882895129d270844f31e97"
fetch_fork "gpui-pre-web"     "07ddcc6833897f34acc83bc3909e932a88ee91a4"
fetch_fork "gpui-pre-wgpu"    "d551119afa6790516d075526cf078790108fa842"
fetch_fork "gpui-pre-windows" "3ff6f0a571715bc318ab4cef4153eaa96e984a55"

echo "All 9 GPUI fork dependencies ready."
