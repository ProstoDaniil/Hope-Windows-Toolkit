$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$dev=Join-Path (Split-Path -Parent $PSScriptRoot) '.devtools'
if(Test-Path -LiteralPath "$dev\cargo\bin\cargo.exe"){
  $env:CARGO_HOME="$dev\cargo"; $env:RUSTUP_HOME="$dev\rustup"
  $env:PATH="$env:CARGO_HOME\bin;$env:PATH"
}
$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot 'target-final'
cargo build --release --locked
if($LASTEXITCODE -ne 0){throw 'Build failed'}
cargo test --release --locked
if($LASTEXITCODE -ne 0){throw 'Tests failed'}
New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
Copy-Item -LiteralPath 'target-final\release\hope-windows-toolkit.exe' -Destination 'dist\HopeWindowsToolkit.exe' -Force
Get-FileHash -LiteralPath 'dist\HopeWindowsToolkit.exe' -Algorithm SHA256

