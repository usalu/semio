param(
    [Parameter(Mandatory)][int]$CargoProcessId,
    [Parameter(Mandatory)][ValidateSet('frozen', 'live', 'retirement-frozen', 'retirement-live', 'world-replacement-live')][string]$Lane
)

$ErrorActionPreference = 'Stop'
$cargo = Get-Process -Id $CargoProcessId -ErrorAction Stop
if ($cargo.ProcessName -ne 'cargo') { throw 'Expected the active Cargo owner' }
$started = $cargo.StartTime
$file = Join-Path $PSScriptRoot "🗑️generated/fem-wgpu-$Lane-current-args.txt"
while ($true) {
    $current = Get-Process -Id $CargoProcessId -ErrorAction SilentlyContinue
    if (!$current -or $current.StartTime -ne $started) { throw 'Cargo exited before the final renderer response was captured' }
    $children = Get-CimInstance Win32_Process -Filter "ParentProcessId=$CargoProcessId AND Name='rustc.exe'"
    foreach ($child in $children) {
        $argument = [regex]::Match($child.CommandLine, '@(?:"([^"]+)"|([^\s"]+))')
        if (!$argument.Success) { continue }
        $source = if ($argument.Groups[1].Success) { $argument.Groups[1].Value } else { $argument.Groups[2].Value }
        if ([IO.Path]::GetFileName($source) -notlike 'cargo-argfile.*') { continue }
        try { $lines = [IO.File]::ReadAllLines($source) } catch [IO.IOException] { continue }
        $target = [Array]::IndexOf($lines, '--target')
        if ($lines.Count -gt 3 -and $lines[0] -eq '--crate-name' -and
            $lines[1] -eq 'semio_renderer_wgpu_component' -and $target -ge 0 -and
            $lines[$target+1] -eq 'wasm32-unknown-unknown') {
            [IO.File]::WriteAllLines($file, $lines, [Text.UTF8Encoding]::new($false))
            [ordered]@{ cargoProcessId = $CargoProcessId; rustcProcessId = $child.ProcessId; lines = $lines.Count; response = $file } | ConvertTo-Json
            return
        }
    }
    Start-Sleep -Seconds 8
}
