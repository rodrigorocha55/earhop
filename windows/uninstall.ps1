# Remove o AirSwitch da inicialização e para o agente.
Get-Process airswitch-agent -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item (Join-Path ([Environment]::GetFolderPath("Startup")) "AirSwitch.lnk") -ErrorAction SilentlyContinue
Write-Host "AirSwitch removido da inicialização. Os arquivos ficam em $env:LOCALAPPDATA\airswitch"
