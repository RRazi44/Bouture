# Essaie Bouture sur un vrai Windows : installation, exemple, tri, corbeille, désinstallation.
param([Parameter(Mandatory)][ValidateSet('msix', 'exe')][string]$Mode)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
New-Item -ItemType Directory dist\captures -Force | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Ecran {
  public struct P { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref P p);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[Ecran]::SetProcessDPIAware() | Out-Null
function Capture($nom) {
  $r = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $b = New-Object Drawing.Bitmap $r.Width, $r.Height
  [Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size)
  $b.Save("$PWD\dist\captures\$Mode-$nom.png")
}
function Clic($x, $y, $attente) {
  $p = New-Object Ecran+P; $p.X = $x; $p.Y = $y
  [Ecran]::ClientToScreen($script:fenetre, [ref]$p) | Out-Null
  [Ecran]::SetCursorPos($p.X, $p.Y) | Out-Null; Start-Sleep -Milliseconds 300
  [Ecran]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80
  [Ecran]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Seconds $attente
}

if ($Mode -eq 'msix') {
  $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Sort-Object FullName | Select-Object -Last 1
  $editeur = (Get-Content store\identite.json -Raw | ConvertFrom-Json).editeur
  $cert = New-SelfSignedCertificate -Type Custom -Subject $editeur -KeyUsage DigitalSignature -CertStoreLocation Cert:\CurrentUser\My `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
  Export-Certificate -Cert $cert -FilePath dist\essai.cer | Out-Null
  Import-Certificate -FilePath dist\essai.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
  Copy-Item dist\Bouture.msix dist\essai.msix
  & $sdk.FullName sign /fd SHA256 /sha1 $cert.Thumbprint dist\essai.msix
  if ($LASTEXITCODE) { throw 'signature' }
  Add-AppxPackage dist\essai.msix
  $app = Get-AppxPackage | Where-Object Publisher -eq $editeur
  Start-Process "shell:AppsFolder\$($app.PackageFamilyName)!Bouture"
} else {
  Start-Process dist\Bouture-Setup.exe -ArgumentList '/S' -Wait
  $lien = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Bouture.lnk'
  if (-not (Test-Path $lien)) { throw 'raccourci absent du bureau' }
  Start-Process $lien
}
Start-Sleep -Seconds 12
Capture 'accueil'
$p = Get-Process Bouture
$script:fenetre = $p.MainWindowHandle
"Fenêtre : « $($p.MainWindowTitle) »"
if ($p.MainWindowTitle -ne 'Bouture') { throw 'fenêtre absente' }
[Ecran]::SetForegroundWindow($fenetre) | Out-Null
$corbeille = (New-Object -ComObject Shell.Application).Namespace(10)
$avant = $corbeille.Items().Count
Clic 330 450 5; Capture 'exemple'
$exemple = Get-ChildItem $env:TEMP -Directory -Filter 'Bouture-exemple-*' | Select-Object -Last 1
"Exemple visible depuis l'Explorateur : $($exemple.FullName)"
Clic 342 164 2; Capture 'question'
Clic 464 481 5; Capture 'tri'
$jetes = $corbeille.Items().Count - $avant
"Fichiers arrivés dans la corbeille : $jetes"
if ($exemple) { "Fichiers restants : $((Get-ChildItem $exemple.FullName -Recurse -File).Count)" }
Stop-Process -Id $p.Id
if ($Mode -eq 'msix') { $app | Remove-AppxPackage } else {
  Start-Process "$env:LOCALAPPDATA\Programs\Bouture\Désinstaller.exe" -ArgumentList '/S' -Wait; Start-Sleep 4
  if (Test-Path "$env:LOCALAPPDATA\Programs\Bouture\Bouture.exe") { throw 'désinstallation incomplète' }
}
if ($jetes -ne 4) { throw 'la corbeille devait recevoir 4 fichiers' }
if (-not $exemple) { throw "l'exemple est invisible hors de l'application" }
