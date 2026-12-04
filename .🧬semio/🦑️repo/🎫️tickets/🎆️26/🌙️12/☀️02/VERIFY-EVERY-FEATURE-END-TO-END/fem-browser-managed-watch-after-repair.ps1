$ErrorActionPreference = 'Stop'
$output = Join-Path $PSScriptRoot '🗑️generated'
$previous = 'ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c'
$renderer = 'df3034880fae48eefa843a5d4a480a33d10db2d6d8f5ba25e99ca4de17ac1748'
$owner = Get-CimInstance Win32_Process -Filter 'ProcessId=39784'
if ($owner -and $owner.Name -eq 'bun.exe' -and
    ([DateTimeOffset]$owner.CreationDate).ToUnixTimeMilliseconds() -eq 1796305084826 -and
    $owner.CommandLine.Contains('fem-browser-managed-issued-publish-rearm-05.out.log')) {
    $process = Get-Process -Id $owner.ProcessId -ErrorAction SilentlyContinue
    if ($process) {
        Write-Output 'Waiting for the previous exact publication watcher'
        while (!$process.HasExited) { [void]$process.WaitForExit(60000) }
    }
}

$priorLog = Join-Path $output 'fem-browser-managed-issued-publish-rearm-05.out.log'
if (Test-Path -LiteralPath $priorLog -PathType Leaf) {
    $resultLine = Get-Content -LiteralPath $priorLog | Where-Object { $_ -match '^\{"guest":.*"labels":' } | Select-Object -Last 1
    if ($resultLine) {
        $result = $resultLine | ConvertFrom-Json
        if ($result.guest -ne $previous -and $result.rendererSha -eq $renderer -and $result.labels.Count -eq 2) {
            if (($result.labels | Where-Object { $_.exitCode -ne 0 }).Count -eq 0) { exit 0 }
            throw 'The previous watcher found a new receipt but browser acceptance failed'
        }
    }
}

$runner = Join-Path $PSScriptRoot 'fem-run-published-browser.mjs'
for ($attempt = 1; $attempt -le 3; $attempt++) {
    $stdout = Join-Path $output ("fem-browser-after-scheduler-repair-$attempt.out.log")
    $stderr = Join-Path $output ("fem-browser-after-scheduler-repair-$attempt.err.log")
    repo tools exec --light bun -- $runner $previous $renderer 135585271 7200000 1> $stdout 2> $stderr
    $result = $LASTEXITCODE
    if ($result -eq 0) { exit 0 }
    if ((Get-Content -LiteralPath $stderr -Raw) -notmatch 'No new issued FEM browser package matched both proxies') {
        exit $result
    }
}
exit 1
