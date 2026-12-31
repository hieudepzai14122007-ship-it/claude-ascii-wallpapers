# Builds the wallpapers into wallpapers\<name>, ready to import in frame-rust.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$scenes = [ordered]@{ spark = ''; fishing = 'sea'; bonsai = 'tree'; planet = 'planet' }
foreach ($name in $scenes.Keys) {
    $features = if ($scenes[$name]) { '--features', $scenes[$name] } else { @() }
    cargo build --release --target-dir target @features
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $file = (Get-Content "wallpapers\$name\project.json" -Raw | ConvertFrom-Json).file
    Copy-Item target\release\claude-ascii.exe "wallpapers\$name\$file"
}
