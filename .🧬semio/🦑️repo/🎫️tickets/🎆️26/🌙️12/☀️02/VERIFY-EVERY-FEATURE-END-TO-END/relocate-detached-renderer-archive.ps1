param([switch]$InterruptedNativeTest)

$ErrorActionPreference = 'Stop'
$sourceRoot = if ($InterruptedNativeTest) { 'J:\t\codex-wgpu-fem\direct-tests' } else { 'J:\t\codex-fem-camera\legacy-cache' }
$root = (Resolve-Path -LiteralPath $sourceRoot).Path
$archive = (Resolve-Path -LiteralPath 'E:/t/codex-fem-retired-authority-scratch').Path
if ($root -ne $sourceRoot -or $archive -ne 'E:\t\codex-fem-retired-authority-scratch') { throw 'Unexpected archive roots' }
$label = if ($InterruptedNativeTest) { 'interrupted-native-test' } else { 'renderer-legacy-cache' }
$destination = Join-Path $archive $label
$receipt = Join-Path $PSScriptRoot '🗑️generated/fem-renderer-archive-relocation.jsonl'
$active = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match '^(cargo|rustc|rust-lld|link|editor_app.*)\.exe$' -and $_.CommandLine.Replace('/','\').Contains($sourceRoot, [StringComparison]::OrdinalIgnoreCase)
}
if ($active) { throw 'A retired compiler archive is in use' }

$moved = 0L
$files = Get-ChildItem -LiteralPath $root -File -Recurse | Where-Object {
    if ($InterruptedNativeTest) {
       $_.Name -like 'semio_renderer_wgpu_shell_tests_windows_2-*' -and $_.Length -ge 1MB
    } else {
       $_.Extension -in @('.rlib', '.rmeta', '.bin', '.pdb') -and $_.Length -gt 32MB
    }
} | Sort-Object Length -Descending
foreach ($file in $files) {
    if ((Get-PSDrive J).Free -ge 4GB) { break }
    if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected reparse point' }
    $from = (Resolve-Path -LiteralPath $file.FullName).Path
    if (!$from.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected source path' }
    $relative = [IO.Path]::GetRelativePath($root, $from)
    $to = [IO.Path]::GetFullPath((Join-Path $destination $relative))
    if (!$to.StartsWith("$destination\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected destination path' }
    if ($to.Length -gt 256 -or (Test-Path -LiteralPath $to)) { continue }
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $to))
    $hash = (Get-FileHash -LiteralPath $from -Algorithm SHA256).Hash
    Move-Item -LiteralPath $from -Destination $to
    if ((Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash -ne $hash) { throw 'Relocated file hash mismatch' }
    Add-Content -LiteralPath $receipt -Value ([pscustomobject]@{ Source = $from; Destination = $to; Bytes = $file.Length; Sha256 = $hash } | ConvertTo-Json -Compress) -Encoding utf8
    $moved += $file.Length
}
[pscustomobject]@{ MovedBytes = $moved; FreeBytes = (Get-PSDrive J).Free } | ConvertTo-Json -Compress
