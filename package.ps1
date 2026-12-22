# Builds the mod and makes release\Sundial-<version>.zip. Installs nothing.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if ((Get-Content 'sundial\Cargo.toml' -Raw) -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"') { throw 'Version not found' }
$name = "Sundial-$($Matches[1])"
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Build failed' }
$dir = "release\$name"
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force "$dir\mods", "$dir\menu" | Out-Null
Copy-Item 'target\release\sundial.dll' "$dir\mods\Sundial.asi"
Copy-Item 'menu\ReglagesMods-sundial.en.ini' "$dir\menu\ReglagesMods.ini"
Copy-Item 'menu\NativeSettings-sundial.en.xml', 'menu\NativeSettings-sundial.fr.xml' "$dir\menu"
Copy-Item 'README.md', 'README.fr.md', 'LICENSE' $dir
Compress-Archive -Path "$dir\*" -DestinationPath "release\$name.zip" -Force
Get-FileHash "release\$name.zip" -Algorithm SHA256 | Select-Object Hash, Path | Format-List
