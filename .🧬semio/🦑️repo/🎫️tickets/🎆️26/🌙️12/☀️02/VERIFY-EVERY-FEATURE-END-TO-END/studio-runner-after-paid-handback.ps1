param(
    [Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$ActorWrapperPid,
    [Parameter(Mandatory)][long]$ActorWrapperBirth
)

$ErrorActionPreference = 'Stop'
$output = Join-Path $PSScriptRoot '🗑️generated'
$lease = [IO.File]::Open((Join-Path $output 'studio-runner-successor.lock'), [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
try {
    $actorLog = 'actor-native-guest-contract-paid-handback.log'
    $expected = Get-CimInstance Win32_Process -Filter "ProcessId=$ActorWrapperPid"
    if ($expected) {
        if (([DateTimeOffset]$expected.CreationDate).ToUnixTimeMilliseconds() -ne $ActorWrapperBirth -or
            $expected.Name -ne 'pwsh.exe' -or
            !$expected.CommandLine.Contains($actorLog) -or
            $expected.CommandLine -notmatch 'G:[\\/]t[\\/]actor-wire') {
            throw 'The actor owner identity changed'
        }
        try { $owner = Get-Process -Id $ActorWrapperPid -ErrorAction Stop }
        catch [Microsoft.PowerShell.Commands.ProcessCommandException] { $owner = $null }
        if ($owner) {
            if (([DateTimeOffset]$owner.StartTime).ToUnixTimeMilliseconds() -ne $ActorWrapperBirth) {
                throw 'The process handle does not match the actor build'
            }
            Write-Output "Waiting for paid handback owner $ActorWrapperPid"
            while (!$owner.WaitForExit(30000)) {
                Write-Output "Paid handback owner $ActorWrapperPid is still running"
            }
        }
    }

    $verdict = Get-Content -LiteralPath (Join-Path $output $actorLog) -Tail 220
    if (!($verdict -match '^test result: ok\. [1-9][0-9]* passed; 0 failed;') -or
        ($verdict -match '^(?:test result: FAILED|error(?:\[E[0-9]+\])?:)')) {
        throw 'The exact paid handback run did not pass'
    }

    $active = @(Get-CimInstance Win32_Process | Where-Object {
        $_.Name -match '^(cargo|rustc|link|rust-lld|pwsh|powershell)\.exe$' -and
        $_.ProcessId -ne $PID -and
        $_.CommandLine -match 'G:[\\/]t[\\/]actor-wire'
    })
    if ($active.Count -ne 0) { throw 'An existing owner still uses the actor target' }

    Write-Output 'Starting the prepared Studio runner build in the released target'
    & (Join-Path $PSScriptRoot 'native-studio-runner-warm-g.ps1')
    exit $LASTEXITCODE
} finally {
    $lease.Dispose()
}
