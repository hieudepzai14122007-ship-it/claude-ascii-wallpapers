# Builds every wallpaper into wallpapers\<name>. With -Install they also go into frame-rust's library.
# -Only clouds,house builds just those.
param([switch]$Install, [string[]]$Only)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$scenes = Get-ChildItem wallpapers -Directory | Where-Object { !$Only -or $_.Name -in $Only }
if (!$scenes) { throw "No such wallpaper: $Only" }
foreach ($scene in $scenes) {
    # Spark is what comes out without a feature.
    $features = if ($scene.Name -ne 'spark') { '--features', $scene.Name } else { @() }
    cargo build --release --target-dir target @features
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $file = (Get-Content "$($scene.FullName)\project.json" -Raw | ConvertFrom-Json).file
    Copy-Item target\release\claude-ascii.exe "$($scene.FullName)\$file"
}
if (!$Install) { return }

# frame-rust keeps the program that is playing open, so it has to stop for a moment.
$was = Get-Process frame-rust -ErrorAction Ignore
if ($was) { $was | Stop-Process -Force; Start-Sleep 2 }
foreach ($scene in $scenes) {
    $to = "$env:LOCALAPPDATA\frame-rust\downloads\claude-$($scene.Name)"
    New-Item -ItemType Directory -Force $to | Out-Null
    Copy-Item "$($scene.FullName)\*" $to -Force
}
if ($was) {
    if (Get-ScheduledTask frame-rust -ErrorAction Ignore) { Start-ScheduledTask frame-rust }
    else { Start-Process "$env:LOCALAPPDATA\Programs\frame-rust\frame-rust.exe" --minimized }
}
"Installed: $($scenes.Name -join ', ')"
