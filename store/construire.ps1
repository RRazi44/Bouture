# Construit dist\Bouture.msix (Rust et SDK Windows requis).
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" | Sort-Object FullName | Select-Object -Last 1
$outils = $sdk.DirectoryName
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$identite = Get-Content store\identite.json -Raw -Encoding utf8 | ConvertFrom-Json

# Le moteur C est inclus dans l'exécutable : rien d'autre à installer.
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --locked
if ($LASTEXITCODE) { throw 'compilation' }

$paquet = 'dist\paquet'
if (Test-Path $paquet) { Remove-Item $paquet -Recurse }
New-Item -ItemType Directory $paquet | Out-Null
Copy-Item target\release\bouture.exe "$paquet\Bouture.exe"
Copy-Item store\images "$paquet\images" -Recurse
Copy-Item LICENSE "$paquet\Licence.txt"
Copy-Item assets\fonts\LICENCES.txt "$paquet\Licences des polices.txt"
$echappe = { param($t) [Security.SecurityElement]::Escape($t) }
$manifeste = (Get-Content store\AppxManifest.xml -Raw -Encoding utf8).
  Replace('@NOM@', (& $echappe $identite.nom)).
  Replace('@EDITEUR@', (& $echappe $identite.editeur)).
  Replace('@EDITEUR_AFFICHE@', (& $echappe $identite.editeurAffiche)).
  Replace('@VERSION@', $version)
[IO.File]::WriteAllText("$PWD\$paquet\AppxManifest.xml", $manifeste)

& "$outils\makepri.exe" createconfig /cf dist\priconfig.xml /dq fr-FR /o | Out-Null
& "$outils\makepri.exe" new /pr $paquet /cf dist\priconfig.xml /of "$paquet\resources.pri" /mn "$paquet\AppxManifest.xml" /o | Out-Null
if ($LASTEXITCODE) { throw 'makepri' }
& "$outils\makeappx.exe" pack /d $paquet /p dist\Bouture.msix /o
if ($LASTEXITCODE) { throw 'makeappx' }
