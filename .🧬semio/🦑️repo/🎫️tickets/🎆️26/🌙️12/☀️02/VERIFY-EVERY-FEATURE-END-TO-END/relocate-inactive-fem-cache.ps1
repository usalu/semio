param(
    [ValidateSet('.rlib', '.rmeta', '.pdb', '.bin')]
    [string[]]$Extensions = @('.rlib'),
    [ValidateSet('build', 'incremental')]
    [string]$LaneArea = 'build',
    [long]$TargetFree = 15GB
)

$ErrorActionPreference = 'Stop'
$roots = @("C:/t/pcache/debug/$LaneArea", "C:/t/bulk/debug/$LaneArea")
$destination = 'J:/t/codex-fem-camera/legacy-cache'
$receipt = Join-Path $PSScriptRoot '🗑️generated/fem-cache-relocation-followup.jsonl'

if (!(Test-Path -LiteralPath $destination -PathType Container)) { throw 'Existing relocation destination is missing' }
$destination = (Resolve-Path -LiteralPath $destination).Path
if (!$destination.StartsWith('J:\t\codex-fem-camera\', [StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected destination' }
$active = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match '^(cargo|rustc|rust-lld|link|editor_app.*)\.exe$' -and $_.CommandLine -match 'C:[\\/]t[\\/](pcache|bulk)([\\/]|\b)'
}
if ($active) { throw 'A retired compiler lane is in use' }

$sources = @{}
$candidates = foreach ($root in $roots) {
    $resolved = (Resolve-Path -LiteralPath $root).Path
    $lane = (Get-Item -LiteralPath $resolved).Parent.Parent.Name
    if ($resolved -ne "C:\t\$lane\debug\$LaneArea" -or $lane -notin @('pcache', 'bulk')) { throw 'Unexpected source lane' }
    $sources[$lane] = $resolved
    Get-ChildItem -LiteralPath $resolved -File -Recurse | Where-Object {
        $_.Extension -in $Extensions -and ($_.Extension -ne '.bin' -or ($LaneArea -eq 'incremental' -and $_.Name -in @('dep-graph.bin', 'query-cache.bin') -and $_.Length -gt 8MB))
    } | ForEach-Object {
        [pscustomobject]@{ Lane = $lane; File = $_ }
    }
}

$moved = 0L
$count = 0
foreach ($candidate in ($candidates | Sort-Object { $_.File.Length } -Descending)) {
    if ((Get-PSDrive C).Free -ge $TargetFree) { break }
    $file = $candidate.File
    $root = $sources[$candidate.Lane]
    $source = (Resolve-Path -LiteralPath $file.FullName).Path
    if (!$source.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected source path or reparse point'
    }
    $relative = [IO.Path]::GetRelativePath($root, $source)
    $targetLane = if ($LaneArea -eq 'build') { $candidate.Lane } else { Join-Path $candidate.Lane $LaneArea }
    $target = [IO.Path]::GetFullPath((Join-Path $destination (Join-Path $targetLane $relative)))
    if (!$target.StartsWith("$destination\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected destination path' }
    if ($target.Length -gt 256) { continue }
    if (Test-Path -LiteralPath $target) { continue }
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
    Move-Item -LiteralPath $source -Destination $target
    if ((Get-Item -LiteralPath $target).Length -ne $file.Length) { throw 'Relocated file size mismatch' }
    $record = [pscustomobject]@{ Source = $source; Destination = $target; Bytes = $file.Length }
    Add-Content -LiteralPath $receipt -Value ($record | ConvertTo-Json -Compress) -Encoding utf8
    $moved += $file.Length
    $count++
}

[pscustomobject]@{ Files = $count; MovedBytes = $moved; FreeBytes = (Get-PSDrive C).Free } | ConvertTo-Json -Compress
