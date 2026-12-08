# Compila Discos+Limpios y deja Discos-Limpios.exe (portable) y Discos-Limpios-Setup.exe (instalador) en la raíz.
# Requisitos: Rust (rustup), Node.js y Visual Studio Build Tools con "Desarrollo para escritorio con C++".
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if ($env:CARGO_HOME) { $env:Path = "$env:CARGO_HOME\bin;$env:Path" }
if (-not (Test-Path node_modules)) { npm ci --no-audit --no-fund }
Get-Process 'Discos-Limpios' -ErrorAction SilentlyContinue | Stop-Process -Force
npx tauri build
if ($LASTEXITCODE -ne 0) { throw 'La compilación falló' }
Copy-Item 'src-tauri\target\release\Discos-Limpios.exe' 'Discos-Limpios.exe' -Force
Get-ChildItem 'src-tauri\target\release\bundle\nsis\*-setup.exe' | Copy-Item -Destination 'Discos-Limpios-Setup.exe' -Force
Write-Host "Listo: $PSScriptRoot\Discos-Limpios.exe"
