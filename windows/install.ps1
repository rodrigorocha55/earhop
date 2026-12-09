# Instala o agente do AirSwitch para iniciar com o Windows (sem janela).
# Uso, na pasta do projeto:  powershell -ExecutionPolicy Bypass -File install.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

Write-Host "Compilando..."
# a saída da compilação também vai para install.log (para o Claude conseguir ler)
$ErrorActionPreference = "Continue"   # o cargo escreve o progresso no stderr
cargo build --release 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath install.log
$code = $LASTEXITCODE
$ErrorActionPreference = "Stop"
if ($code -ne 0) { throw "falha na compilação (detalhes em install.log)" }

$dest = Join-Path $env:LOCALAPPDATA "airswitch"
New-Item -ItemType Directory -Force -Path $dest | Out-Null

# para o agente antigo, se estiver rodando
Get-Process airswitch-agent -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

Copy-Item target\release\airswitch-agent.exe $dest -Force
Copy-Item target\release\airswitch.exe $dest -Force
Copy-Item assets\airswitch.ico $dest -Force

# atalho na pasta Inicializar do usuário
$startup = [Environment]::GetFolderPath("Startup")
$lnk = Join-Path $startup "AirSwitch.lnk"
$sh = New-Object -ComObject WScript.Shell
$s = $sh.CreateShortcut($lnk)
$s.TargetPath = Join-Path $dest "airswitch-agent.exe"
$s.WorkingDirectory = $dest
$s.IconLocation = (Join-Path $dest "airswitch.ico")
$s.Description = "AirSwitch - troca automática do AirPods"
$s.Save()

Start-Process (Join-Path $dest "airswitch-agent.exe")
Write-Host ""
Write-Host "Pronto. O agente está rodando e vai iniciar junto com o Windows."
Write-Host "Log: $dest\agent.log"
Write-Host "Ver o log ao vivo:  Get-Content `"$dest\agent.log`" -Wait -Tail 20"
