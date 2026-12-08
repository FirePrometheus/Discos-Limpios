# Descarga el SDK oficial de Everything (voidtools) y deja Everything64.dll junto a Discos-Limpios.exe.
# La DLL no se incluye en el repositorio: se obtiene siempre desde el sitio oficial.
param([string]$Destino = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'
if (-not (Test-Path (Join-Path $Destino 'Discos-Limpios.exe'))) { $Destino = $PSScriptRoot }
$tmp = Join-Path $env:TEMP ('everything-sdk-' + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    $zip = Join-Path $tmp 'Everything-SDK.zip'
    Invoke-WebRequest 'https://www.voidtools.com/Everything-SDK.zip' -OutFile $zip -UseBasicParsing
    Expand-Archive $zip -DestinationPath $tmp -Force
    $dll = Get-ChildItem $tmp -Recurse -Filter 'Everything64.dll' | Select-Object -First 1
    if (-not $dll) { throw 'No se encontró Everything64.dll en el SDK' }
    if ((Get-AuthenticodeSignature $dll.FullName).Status -ne 'Valid') { throw 'La firma digital de la DLL no es válida' }
    Copy-Item $dll.FullName (Join-Path $Destino 'Everything64.dll') -Force
    Write-Host "Everything64.dll copiada en $Destino"
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
