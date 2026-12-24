# Fetches the exact pinned Apache-2.0 GPUI fork commits required by Cargo.toml [patch.crates-io].
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force 'forks' | Out-Null

$forks = @(
  @{ name = 'gpui-base';        sha = '25216199b35b1c5abb4156ff118110dbde629a2f' },
  @{ name = 'gpui-component';   sha = '710e2e046fdb4b4cfa8ed9241a774fbae743beac' },
  @{ name = 'gpui-pre';         sha = 'c0bd0af2e2a8d71a9c72430d7c281ebc0fcaf146' },
  @{ name = 'gpui-pre-apple';   sha = '7d32dc84f15aa6f36ad66a847f6b0785b79e91ee' },
  @{ name = 'gpui-pre-linux';   sha = 'f57467f57345974624227589a97b5c63a5b4a026' },
  @{ name = 'gpui-pre-macos';   sha = '1b95bff1d29af0a6d6882895129d270844f31e97' },
  @{ name = 'gpui-pre-web';     sha = '07ddcc6833897f34acc83bc3909e932a88ee91a4' },
  @{ name = 'gpui-pre-wgpu';    sha = 'd551119afa6790516d075526cf078790108fa842' },
  @{ name = 'gpui-pre-windows'; sha = '3ff6f0a571715bc318ab4cef4153eaa96e984a55' }
)

foreach ($f in $forks) {
  $dest = "forks\$($f.name)"
  if (Test-Path "$dest\Cargo.toml") {
    Write-Host "[ok] $dest already present"
    continue
  }
  Write-Host "[fetch] $($f.name) @ $($f.sha)"
  $tar = "$env:RUNNER_TEMP\$($f.name).tar.gz"
  Invoke-WebRequest -Uri "https://codeload.github.com/ibisjp/$($f.name)/tar.gz/$($f.sha)" -OutFile $tar
  if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
  New-Item -ItemType Directory -Force $dest | Out-Null
  tar -xzf $tar --strip-components=1 -C $dest
  Remove-Item -Force $tar
}
Write-Host 'All 9 GPUI fork dependencies ready.'
