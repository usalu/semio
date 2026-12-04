$ErrorActionPreference = 'Stop'
$owners = @(
    @{ Id = 64576; Created = 1796368014244; Name = 'powershell.exe'; Token = 'native-wfc-bitmap-grid2d-sequential-retry.ps1' },
    @{ Id = 68548; Created = 1796371378668; Name = 'pwsh.exe'; Token = 'semio-os-infinite-world-host' }
)
foreach ($owner in $owners) {
    $observed = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $owner.Id)
    if ($observed -and $observed.Name -eq $owner.Name -and $observed.CommandLine.Contains($owner.Token) -and ([DateTimeOffset]$observed.CreationDate).ToUnixTimeMilliseconds() -eq $owner.Created) {
        $process = Get-Process -Id $owner.Id -ErrorAction SilentlyContinue
        if ($process -and ([DateTimeOffset]$process.StartTime).ToUnixTimeMilliseconds() -eq $owner.Created) {
            Write-Output "Waiting for verified $($owner.Token) PID $($owner.Id)"
            $process.WaitForExit()
        }
    }
}
$other = Get-CimInstance Win32_Process -Filter "Name='cargo.exe'" | Where-Object { $_.CommandLine -match 'semio-s-artifact-wfc-grid3d-editor' }
if ($other) {
    Write-Output "Grid3D already has a Cargo owner: $($other.ProcessId). Retry withheld."
    exit 3
}
$workspace = 'C:/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d'
$log = Join-Path $PSScriptRoot '🗑️generated/native-wfc-grid3d-registered-fresh.log'
Write-Output 'Starting one registered Grid3D editor suite retry'
Push-Location $workspace
try {
    $ErrorActionPreference = 'Continue'
    repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked -p semio-s-artifact-wfc-grid3d-editor --lib *> $log
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
} finally { Pop-Location }
if ($code -ne 0) { Write-Output "Grid3D retry failed with exit $code"; exit $code }
$result = Get-Content -LiteralPath $log -Raw
if ($result -notmatch 'test result: ok\. [1-9][0-9]* passed; 0 failed') { Write-Output 'Grid3D retry did not report a nonempty passing suite'; exit 1 }
Write-Output 'Grid3D editor suite passed'
