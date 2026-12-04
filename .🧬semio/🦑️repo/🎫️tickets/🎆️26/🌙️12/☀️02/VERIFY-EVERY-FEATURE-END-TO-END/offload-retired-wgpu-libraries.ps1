param(
    [long]$MinimumLibraryBytes = 120MB,
    [long]$TargetFree = 14GB,
    [ValidateSet('.rlib', '.rmeta', '.pdb', '.dll', '.o')][string[]]$Extensions = @('.rlib'),
    [ValidateSet('codex-wgpu-fem-build', 'codex-stage3db', 'codex-native2db')][string]$Lane = 'codex-wgpu-fem-build',
    [ValidateSet('semio-plugin-actor-input-decoder')][string]$Package
)

$ErrorActionPreference = 'Stop'
$retired = "J:\t\$Lane"
$offload = 'G:\semio-offload'
$destination = Join-Path $offload $Lane.Replace('codex-', 'retired-')
$receipt = Join-Path $PSScriptRoot '🗑️generated/retired-wgpu-library-offload.jsonl'

if ((Resolve-Path -LiteralPath $retired).Path -ne $retired -or (Resolve-Path -LiteralPath $offload).Path -ne $offload) {
    throw 'Unexpected cache or offload location'
}
if ((Get-Volume -DriveLetter G).DriveType -ne 'Fixed' -or (Get-PSDrive G).Free -lt 24GB) {
    throw 'The local offload volume needs 24 GiB free'
}
if (Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match '^(cargo|rustc|rust-lld|link)\.exe$' -and $_.CommandLine -match ('[\\/]' + [regex]::Escape($Lane) + '[\\/]')
}) {
    throw 'The retired native cache is in use'
}

$build = "$retired\debug\build"
$packages = if ($Package) { Get-Item -LiteralPath (Join-Path $build $Package) } else { Get-ChildItem -LiteralPath $build -Directory }
$entries = $packages | ForEach-Object {
    Get-ChildItem -LiteralPath $_.FullName -Directory | ForEach-Object {
        $output = Join-Path $_.FullName 'out'
        if (Test-Path -LiteralPath $output -PathType Container) {
            Get-ChildItem -LiteralPath $output -File | Where-Object Extension -In $Extensions
        }
    }
}
foreach ($file in ($entries | Where-Object Length -ge $MinimumLibraryBytes | Sort-Object Length -Descending)) {
    if ((Get-PSDrive J).Free -ge $TargetFree) { break }
    $source = (Resolve-Path -LiteralPath $file.FullName).Path
    $relative = [IO.Path]::GetRelativePath($retired, $source)
    $target = [IO.Path]::GetFullPath((Join-Path $destination $relative))
    if (!$source.StartsWith("$retired\", [StringComparison]::OrdinalIgnoreCase) -or
        !$target.StartsWith("$destination\", [StringComparison]::OrdinalIgnoreCase) -or
        $source.Length -gt 256 -or $target.Length -gt 256 -or
        $file.Attributes -band [IO.FileAttributes]::ReparsePoint -or (Test-Path -LiteralPath $target)) {
        throw 'Unexpected library identity'
    }
    for ($parent = $file.Directory; $parent.FullName.StartsWith($retired, [StringComparison]::OrdinalIgnoreCase); $parent = $parent.Parent) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected source junction' }
    }
    $targetParent = Split-Path -LiteralPath $target
    [IO.Directory]::CreateDirectory($targetParent) | Out-Null
    for ($parent = Get-Item -LiteralPath $targetParent; $parent.FullName.StartsWith($offload, [StringComparison]::OrdinalIgnoreCase); $parent = $parent.Parent) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected destination junction' }
    }
    Copy-Item -LiteralPath $source -Destination $target
    $hash = (Get-FileHash -LiteralPath $source).Hash
    if ((Get-FileHash -LiteralPath $target).Hash -ne $hash) { throw 'The archived copy failed verification' }
    Remove-Item -LiteralPath $source
    [pscustomobject]@{ Source = $source; Destination = $target; Bytes = $file.Length; Sha256 = $hash } |
        ConvertTo-Json -Compress | Add-Content -LiteralPath $receipt -Encoding utf8
}
(Get-PSDrive J).Free
