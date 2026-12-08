# Compila Discos+Limpios y deja Discos-Limpios.exe en la raíz del proyecto.
# Requisitos: Rust (rustup), Node.js y Visual Studio Build Tools con "Desarrollo para escritorio con C++".
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if ($env:CARGO_HOME) { $env:Path = "$env:CARGO_HOME\bin;$env:Path" }
if (-not (Test-Path node_modules)) { npm ci --no-audit --no-fund }
Get-Process 'Discos-Limpios' -ErrorAction SilentlyContinue | Stop-Process -Force
npx tauri build --no-bundle
if ($LASTEXITCODE -ne 0) { throw 'La compilación falló' }
Copy-Item 'src-tauri\target\release\discos-limpios.exe' 'Discos-Limpios.exe' -Force
Write-Host "Listo: $PSScriptRoot\Discos-Limpios.exe"
