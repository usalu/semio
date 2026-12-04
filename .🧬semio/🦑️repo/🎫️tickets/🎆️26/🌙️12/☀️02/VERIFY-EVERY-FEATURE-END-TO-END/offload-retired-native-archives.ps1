param([ValidateSet('3db','rs3')][string]$lane)
$ErrorActionPreference = 'Stop'
$root = "C:\t\$lane"
$sourceRoot = "$root\debug\build"
$archiveParent = 'E:\t\codex-fem-retired-authority-scratch'
$archive = Join-Path $archiveParent $lane
$parent = Get-Item -LiteralPath $archiveParent
if ($parent.FullName -ne $archiveParent -or !$parent.PSIsContainer -or ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected archive parent' }
[IO.Directory]::CreateDirectory($archive) | Out-Null
$receipt = Join-Path $PSScriptRoot "🗑️generated/$lane-library-offload.jsonl"
foreach ($path in @($root,$sourceRoot,$archive)) {
    $directory = Get-Item -LiteralPath $path
    if ($directory.FullName -ne $path -or !$directory.PSIsContainer -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Unexpected retired-cache path $path"
    }
}
if ((Get-Volume -DriveLetter E).DriveType -ne 'Fixed' -or (Get-PSDrive E).Free -lt 24GB) {
    throw 'The verified archive volume has insufficient local free space'
}
function Assert-LaneUnused {
    $live = Get-CimInstance Win32_Process | Where-Object {
        $_.Name -match '^(cargo|rustc|rust-lld|link|wasm-component-ld|bun|node|editor.*)\.exe$' -and
        $_.CommandLine -match ('(?i)[Cc]:[\\/]+t[\\/]+' + [regex]::Escape($lane) + '(?:[\\/]|[ " ]|$)')
    }
    if ($live) { throw ('Retired lane has a live command: ' + (($live | ForEach-Object ProcessId) -join ', ')) }
}
Assert-LaneUnused
$files = Get-ChildItem -LiteralPath $sourceRoot -File -Recurse -Filter '*.rlib' | Where-Object { $_.LastWriteTimeUtc -lt [datetime]'2026-12-02T00:00:00Z' } | Sort-Object Length -Descending
foreach ($file in $files) {
    if ((Get-PSDrive C).Free -ge 14GB) { break }
    $source = (Resolve-Path -LiteralPath $file.FullName).Path
    $relative = [IO.Path]::GetRelativePath($root, $source)
    $target = [IO.Path]::GetFullPath((Join-Path $archive $relative))
    if (!$source.StartsWith("$sourceRoot\", [StringComparison]::OrdinalIgnoreCase) -or
        !$target.StartsWith("$archive\", [StringComparison]::OrdinalIgnoreCase) -or
        $source.Length -gt 256 -or $target.Length -gt 256 -or
        ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Unexpected library identity $source" }
    if (Test-Path -LiteralPath $target) { continue }
    for ($parent = $file.Directory; $parent.FullName.StartsWith($root, [StringComparison]::OrdinalIgnoreCase); $parent = $parent.Parent) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Unexpected link in source $source" }
    }
    $targetParent = Split-Path -LiteralPath $target
    [IO.Directory]::CreateDirectory($targetParent) | Out-Null
    for ($parent = Get-Item -LiteralPath $targetParent; $parent.FullName.StartsWith($archive, [StringComparison]::OrdinalIgnoreCase); $parent = $parent.Parent) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Unexpected link in archive $target" }
    }
    [IO.File]::Copy($source, $target, $false)
    $hash = (Get-FileHash -LiteralPath $source).Hash
    if ((Get-Item -LiteralPath $target).Length -ne $file.Length -or (Get-FileHash -LiteralPath $target).Hash -ne $hash) {
        throw "Archive verification failed $target"
    }
    $current = Get-Item -LiteralPath $source
    if ($current.LastWriteTimeUtc -ne $file.LastWriteTimeUtc -or $current.Length -ne $file.Length) {
        throw "Retired library changed during archive $source"
    }
    Assert-LaneUnused
    Remove-Item -LiteralPath $source
    [pscustomobject]@{Source=$source;Destination=$target;Bytes=$file.Length;Sha256=$hash} |
        ConvertTo-Json -Compress | Add-Content -LiteralPath $receipt -Encoding utf8
}
(Get-PSDrive C).Free
