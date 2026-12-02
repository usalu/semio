param(
    [long]$TargetFree = 12GB,
    [ValidateSet('incremental', 'metadata', 'libraries')]
    [string]$DataKind = 'incremental'
)

$ErrorActionPreference = 'Stop'
$archive = 'J:\t\codex-fem-camera\legacy-cache'
$selected = if ($DataKind -eq 'incremental') { "$archive\bulk\incremental" } else { $archive }
$directory = (Resolve-Path -LiteralPath $selected).Path
if ($directory -ne $selected) { throw 'Unexpected archive location' }
$active = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match '^(cargo|rustc|rust-lld|link)\.exe$' -and $_.CommandLine -match '[\\/]legacy-cache[\\/]'
}
if ($active) { throw 'The retired compiler archive is in use' }

$receipt = Join-Path $PSScriptRoot "🗑️generated/fem-retired-$DataKind-reclaimed.jsonl"
$files = Get-ChildItem -LiteralPath $directory -File -Recurse | Where-Object {
    if ($DataKind -eq 'incremental') { $_.Name -in 'dep-graph.bin', 'query-cache.bin' }
    elseif ($DataKind -eq 'metadata') { $_.Extension -in '.pdb', '.rmeta' }
    else { $_.Extension -eq '.rlib' }
}
$before = (Get-PSDrive J).Free
$freed = 0L
$count = 0
foreach ($file in ($files | Sort-Object Length -Descending)) {
    if ((Get-PSDrive J).Free -ge $TargetFree) { break }
    $current = Get-Item -LiteralPath $file.FullName
    $resolved = (Resolve-Path -LiteralPath $current.FullName).Path
    if (!$resolved.StartsWith("$directory\", [StringComparison]::OrdinalIgnoreCase) -or $resolved.Length -gt 256 -or $current.Length -ne $file.Length -or $current.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Unexpected cache file identity'
    }
    for ($parent = $current.Directory; $parent.FullName.StartsWith($archive, [StringComparison]::OrdinalIgnoreCase); $parent = $parent.Parent) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected archive junction' }
    }
    Remove-Item -LiteralPath $resolved
    Add-Content -LiteralPath $receipt -Value ([pscustomobject]@{ Removed = $resolved; Bytes = $current.Length } | ConvertTo-Json -Compress) -Encoding utf8
    $freed += $current.Length
    $count++
}
[pscustomobject]@{ Before = $before; RemovedFiles = $count; RemovedBytes = $freed; FreeBytes = (Get-PSDrive J).Free } | ConvertTo-Json -Compress
