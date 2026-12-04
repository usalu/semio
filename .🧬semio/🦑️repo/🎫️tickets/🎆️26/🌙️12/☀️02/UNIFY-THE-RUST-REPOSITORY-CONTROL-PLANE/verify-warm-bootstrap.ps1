param([string]$Checkout,[string]$Node,[string]$ProvenHome,[string]$Scratch)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$script:Checkout = $Checkout
$script:Node = $Node
$script:VerifiedNodeDirectory = $null
$script:VerifiedRepoDirectory = $null
$env:LOCALAPPDATA = $Scratch
$script:Trace = [Collections.Generic.List[string]]::new()
$script:LauncherInstall = 'fixture-stage.mjs'
$script:LauncherBin = Join-Path $Scratch 'stage'
$script:Stable = Join-Path $ProvenHome '.local/bin/repo'
$script:Published = $script:Stable
$repoRoot = $Checkout
$StopRepoPython = $false
$SkipGlobalCliInstall = $false

$bootstrap = Join-Path $Checkout '🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1'
$tokens = $null
$errors = $null
$parsed = [Management.Automation.Language.Parser]::ParseFile($bootstrap,[ref]$tokens,[ref]$errors)
if ($errors.Count -ne 0) { throw ($errors | Out-String) }
$raw = $parsed.Extent.Text
$start = $raw.IndexOf('#region 🧱️RepoBootstrap')
$end = $raw.IndexOf('#endregion 🧱️RepoBootstrap')
if ($start -lt 0 -or $end -le $start) { throw 'Bootstrap region absent' }
$run = [scriptblock]::Create($raw.Substring($start,$end-$start))

$refresh = $parsed.Find({ param($ast) $ast -is [Management.Automation.Language.FunctionDefinitionAst] -and $ast.Name -eq 'Refresh-CurrentProcessPath' }, $true)
. ([scriptblock]::Create($refresh.Extent.Text))
function Join-HomePath { param([string[]]$Segments) return (Join-Path $env:HOME ($Segments -join '/')) }
function Write-Step { param($Message) }
function Stop-RepoPythonProcesses { param($RepoRoot,[switch]$Consent) $script:Trace.Add('python-check') }
function Get-CommandPathOrThrow {
    param($Label,$Candidates)
    if ($Label -eq 'Node.js') { return $script:Node }
    $expected = (Split-Path -Parent $script:Published) + ';'
    if (-not $env:Path.StartsWith($expected,[StringComparison]::Ordinal)) { throw "PATH did not prioritize the public dispatcher" }
    return $script:Published
}
$priority = $parsed.Find({ param($ast) $ast -is [Management.Automation.Language.FunctionDefinitionAst] -and $ast.Name -eq 'Set-UserPathPriority' }, $true)
. ([scriptblock]::Create($priority.Extent.Text))
function Invoke-RepoCommand {
    param($FilePath,$ArgumentList,$WorkingDirectory)
    if ($FilePath -eq $script:Node) {
        if (($ArgumentList -join '|') -ne ($script:LauncherInstall+'|'+$script:LauncherBin)) { throw 'Incorrect native seed arguments' }
        $script:Trace.Add('stage0'); return
    }
    $script:Trace.Add(([IO.Path]::GetFileName($FilePath) + ' ' + ($ArgumentList -join ' ')))
    if (($ArgumentList -join ' ') -eq 'run repo-mcp:install') {
        if ($env:HOME -eq $ProvenHome) {
            if ($FilePath -ne $script:Stable -or -not $env:Path.StartsWith((Split-Path -Parent $script:Stable) + ';')) { throw 'warm setup used an unverified path' }
        } else {
            if ($FilePath -ne (Join-Path $script:LauncherBin 'repo.exe') -or -not $env:Path.StartsWith($script:LauncherBin + ';')) { throw 'cold setup did not select stage0' }
            Copy-Item -LiteralPath (Join-Path $ProvenHome '.local') -Destination $env:HOME -Recurse
        }
    }
}
function Expect-Trace {
    param([string[]]$Expected)
    if (($script:Trace -join '|') -cne ($Expected -join '|')) { throw "Unexpected trace $($script:Trace -join ', ')" }
    $script:Trace.Clear()
}
$env:HOME = $ProvenHome
$env:Path = 'fixture-shadow;system'
$env:SKIP_REPO_BOOTSTRAP = '0'
$SkipRepoBootstrap = $false
$commands = @('repo --help','repo dependencies sync --all','repo run workspace:setup','repo run @semio-tech/repo-developer-tools:setup-debugger')
& $run
Expect-Trace (@('python-check','repo run repo-mcp:install') + $commands)
& $run
Expect-Trace (@('python-check','repo run repo-mcp:install') + $commands)
Refresh-CurrentProcessPath
$null = Get-CommandPathOrThrow -Label 'repo' -Candidates @('repo.exe')
if ('fixture-shadow' -cnotin ($env:Path -split ';')) { throw 'unrelated process PATH component was lost' }
$SkipRepoBootstrap = $true
& $run
Expect-Trace @()
$SkipRepoBootstrap = $false
$env:SKIP_REPO_BOOTSTRAP = '1'
& $run
Expect-Trace @()
$env:SKIP_REPO_BOOTSTRAP = '0'
$script:VerifiedRepoDirectory = $null
$env:HOME = Join-Path $Scratch ('pw-' + [Guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Path $env:HOME -Force | Out-Null
$script:Published = Join-Path $env:HOME '.local/bin/repo'
& $run
Expect-Trace (@('python-check','stage0','repo.exe run repo-mcp:install') + $commands)
Write-Output 'PowerShell parsed and exercised cold install, two warm selections, path precedence and both skip switches'
