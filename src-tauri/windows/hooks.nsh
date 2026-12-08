; Ganchos del instalador de Discos+Limpios (NSIS)

!macro NSIS_HOOK_POSTINSTALL
  ; Acelerador opcional: descarga el SDK oficial de Everything (voidtools) y verifica su firma.
  ; Si no hay internet o falla, la app funciona igual con su recorrido paralelo.
  DetailPrint "Descargando el acelerador de Everything (opcional)..."
  nsExec::ExecToLog 'powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "$INSTDIR\obtener-everything-sdk.ps1" -Destino "$INSTDIR"'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; La DLL se descargó después de instalar: el desinstalador la quita explícitamente.
  Delete "$INSTDIR\Everything64.dll"
!macroend
