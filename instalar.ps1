# Instalador en una línea de Discos+Limpios.
# Uso (PowerShell):  irm https://raw.githubusercontent.com/FirePrometheus/Discos-Limpios/main/instalar.ps1 | iex
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$url = 'https://github.com/FirePrometheus/Discos-Limpios/releases/latest/download/Discos-Limpios-Setup.exe'
$setup = Join-Path $env:TEMP 'Discos-Limpios-Setup.exe'
Write-Host 'Descargando Discos+Limpios...' -ForegroundColor Red
Invoke-WebRequest $url -OutFile $setup -UseBasicParsing
Write-Host 'Instalando (sin permisos de administrador)...' -ForegroundColor Red
Start-Process $setup -ArgumentList '/S' -Wait
Remove-Item $setup -Force -ErrorAction SilentlyContinue
$exe = Join-Path $env:LOCALAPPDATA 'Discos+Limpios\Discos-Limpios.exe'
if (Test-Path $exe) {
    Write-Host 'Listo. Abriendo Discos+Limpios; también lo encuentras en el menú Inicio.' -ForegroundColor Green
    Start-Process $exe
} else {
    Write-Host 'Listo. Busca "Discos+Limpios" en el menú Inicio.' -ForegroundColor Green
}
