# Installs the built package like a user would, checks that the app starts, keeps
# running and creates its database, then uninstalls it again.
$ErrorActionPreference = 'Stop'

$setup = Get-Item target/release/bundle/nsis/*-setup.exe
$install = Start-Process $setup -ArgumentList '/S' -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "Installer failed: $($install.ExitCode)" }

$folder = "$env:LOCALAPPDATA\Screentime"
$app = Start-Process "$folder\screentime.exe" -ArgumentList '--hidden' -PassThru
Start-Sleep -Seconds 15
if ($app.HasExited) { throw "The app exited with code $($app.ExitCode)" }

$database = "$env:LOCALAPPDATA\io.github.timurthedoer.screentime\screentime.db"
if (-not (Test-Path $database)) { throw 'No database was created' }

Stop-Process $app -Force
$app.WaitForExit()

Start-Process "$folder\uninstall.exe" -ArgumentList '/S' -Wait
for ($i = 0; $i -lt 30 -and (Test-Path "$folder\screentime.exe"); $i++) { Start-Sleep -Seconds 1 }
if (Test-Path "$folder\screentime.exe") { throw 'The uninstaller left the app behind' }

Write-Host 'Installed, started and uninstalled.'
