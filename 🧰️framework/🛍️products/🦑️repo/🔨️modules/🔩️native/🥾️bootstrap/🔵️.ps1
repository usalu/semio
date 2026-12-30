#region 🧲️Header
#
# 2026 Ueli Saluz <ueli@semio-tech.com>
#
# Specs: Zero-touch Windows-native bootstrap that installs Node.js, uv and rustup from checksum-pinned archives and builds the `repo` launcher (which provisions the pinned JavaScript runtime itself) (Go is provisioned by the repository into its tools partition) (repo pins), installs the remaining machine dependencies with winget when missing, prepares repo-local caches and env vars, applies repo-local git settings (core.longpaths) and syncs workspace dependencies. Needs no elevation: the cache partitions are directories with per-directory NTFS case sensitivity.
#
# Summary: Windows-native bootstrap for the compose monorepo. Invoke from a fresh clone with Windows PowerShell 5.1 or PowerShell 7:
# `powershell -NoProfile -ExecutionPolicy Bypass -File "🧰️framework\🛍️products\🦑️repo\🔨️modules\🔩️native\🥾️bootstrap\🔵️.ps1" setup`
# `repo setup native rust` installs only Rust and its C++ linker; `repo setup native node` (`… 🔵️.ps1 node`) installs only the pinned Node.js.
# Saved as UTF-8 with BOM: Windows PowerShell 5.1
# decodes a BOM-less script with the ANSI code page and would turn every emoji path literal below into a different path.
#
#endregion 🧲️Header

[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet("setup", "rust", "node", "rust-toolchain", "launcher")]
    [string]$Command = "setup",
    [ValidateNotNullOrEmpty()]
    [string]$Destination,
    [switch]$SkipMachineInstall,
    [switch]$SkipGlobalCliInstall,
    [switch]$SkipPlaywrightInstall,
    [switch]$SkipRepoBootstrap,
    [switch]$StopRepoPython,
    [switch]$InstallDespiteHold
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$OutputEncoding = [System.Text.UTF8Encoding]::new($false)

#region 🎯️Targets
$script:PythonKind = "3.14"
$script:VerifiedNodeDirectory = $null
$script:VerifiedRepoDirectory = $null
#endregion 🎯️Targets

#region 🔧️Helpers
function Write-Step {
    param([string]$Message)
    Write-Host "[compose] $Message"
}

function Get-RepoRoot {
    param([string]$Start = $PSScriptRoot)
    $explicit = [bool]$env:SEMIO_WORKSPACE_ROOT
    $dir = (Resolve-Path -LiteralPath $(if ($explicit) { $env:SEMIO_WORKSPACE_ROOT } else { $Start })).Path
    for ($i = 0; $i -lt 32; $i++) {
        $project = Join-Path $dir "📋️project.json"
        $package = Join-Path $dir "package.json"
        if ((Test-Path -LiteralPath $project -PathType Leaf) -and (Test-Path -LiteralPath $package -PathType Leaf) -and
            -not ((Get-Item -LiteralPath $project).Attributes -band [IO.FileAttributes]::ReparsePoint) -and
            -not ((Get-Item -LiteralPath $package).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            $json = Get-Content -LiteralPath $package -Raw
            if ([string]::IsNullOrWhiteSpace($json)) { throw "Invalid workspace package: $package" }
            $manifest = $json | ConvertFrom-Json -ErrorAction Stop
            if ($null -ne $manifest) {
                $property = $manifest.PSObject.Properties | Where-Object { $_.Name -ceq "workspaces" }
                if ($null -ne $property -and ($property.Value -is [Array] -or $property.Value -is [PSCustomObject])) {
                    return $dir
                }
            }
        }
        if ($explicit) { break }
        $parent = Split-Path $dir -Parent
        if (-not $parent -or $parent -eq $dir) { break }
        $dir = $parent
    }
    throw "Workspace root requires paired package.json workspaces and 📋️project.json"
}

function Join-HomePath {
    param([string[]]$Segments)
    $path = $HOME
    foreach ($segment in $Segments) {
        $path = Join-Path $path $segment
    }
    return $path
}

function Ensure-Directory {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) {
        New-Item -ItemType Directory -Path $Path -Force | Out-Null
    }
}

function Refresh-CurrentProcessPath {
    $machinePath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $extraPaths = @(
        (Join-HomePath @(".cargo", "bin")),
        (Join-HomePath @(".local", "bin")),
        (Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Links")
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }
    $segments = @($script:VerifiedRepoDirectory, $script:VerifiedNodeDirectory, $machinePath, $userPath) + $extraPaths + @($env:Path)
    $env:Path = (($segments -join ";") -split ";" | Where-Object { $_ } | Select-Object -Unique) -join ";"
}

function Set-UserPathPriority {
    param([string[]]$PreferredEntries)

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $segments = @()
    if ($userPath) {
        $segments = ($userPath -split ";") | Where-Object { $_ }
    }

    $normalizedPreferred = @($PreferredEntries | Where-Object { $_ } | Select-Object -Unique)
    $remaining = @($segments | Where-Object { $normalizedPreferred -notcontains $_ })
    $ordered = @($normalizedPreferred + $remaining | Select-Object -Unique)
    $updated = $ordered -join ";"
    [Environment]::SetEnvironmentVariable("Path", $updated, "User")
    $env:Path = (($ordered + (($env:Path -split ";") | Where-Object { $_ })) | Select-Object -Unique) -join ";"
}

function Test-WingetPackageInstalled {
    param([string]$Id)
    $output = & winget list --exact --id $Id --accept-source-agreements --disable-interactivity 2>&1
    return $LASTEXITCODE -eq 0 -and (($output | Out-String) -match [Regex]::Escape($Id))
}

function Sync-WingetPackage {
    param(
        [string]$Id,
        [string]$Label,
        [string[]]$AdditionalArguments = @()
    )

    if (Test-WingetPackageInstalled -Id $Id) {
        Write-Step "$Label ($Id) is already installed."
        return
    }

    $baseArguments = @(
        "--exact",
        "--id",
        $Id,
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
        "--silent"
    ) + $AdditionalArguments

    Write-Step "Installing $Label ($Id)..."
    & winget install @baseArguments
    if ($LASTEXITCODE -ne 0) {
        throw "winget install failed for $Id"
    }
}

function Set-UserEnvironmentVariable {
    param(
        [string]$Name,
        [string]$Value
    )

    [Environment]::SetEnvironmentVariable($Name, $Value, "User")
    Set-Item -Path ("Env:{0}" -f $Name) -Value $Value
}

function Invoke-RepoCommand {
    param(
        [string]$FilePath,
        [string[]]$ArgumentList,
        [string]$WorkingDirectory,
        [int[]]$SuccessCodes = @(0)
    )

    Write-Step ("Running: {0} {1}" -f $FilePath, ($ArgumentList -join " "))
    Push-Location $WorkingDirectory
    try {
        & $FilePath @ArgumentList
        if ($SuccessCodes -notcontains $LASTEXITCODE) {
            throw "Command failed: $FilePath $($ArgumentList -join ' ')"
        }
    } finally {
        Pop-Location
    }
}

function Get-FirstCommandPath {
    param([string[]]$Candidates)

    foreach ($candidate in $Candidates) {
        if (Test-Path -LiteralPath $candidate) {
            return (Resolve-Path $candidate).Path
        }

        $command = Get-Command $candidate -ErrorAction SilentlyContinue
        if ($null -ne $command) {
            return $command.Source
        }
    }

    return $null
}

function Get-CommandPathOrThrow {
    param(
        [string]$Label,
        [string[]]$Candidates
    )

    $path = Get-FirstCommandPath -Candidates $Candidates
    if (-not $path) {
        throw "$Label was not found on PATH after bootstrap."
    }

    return $path
}

function Test-ElevatedSession {
    $principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Get-HostArchitecture {
    $native = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    if ($native -eq "ARM64") { return "arm64" }
    return "x64"
}

function Get-PinnedAsset {
    param([string]$Tool)

    $architecture = Get-HostArchitecture
    $assets = (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.Pins.const.assets
    $asset = $assets | Where-Object { $_.tool -eq $Tool -and $_.platform -eq "win32" -and $_.arch -eq $architecture } | Select-Object -First 1
    if ($null -eq $asset) {
        throw "No pinned $Tool for win32/$architecture in $script:PinsFile."
    }
    return $asset
}

function Get-InstalledVersion {
    param([string]$Command)

    $path = Get-FirstCommandPath @($Command)
    if (-not $path) { return $null }
    $output = (& $path "--version" 2>$null | Out-String)
    if ($LASTEXITCODE -ne 0) { $output = (& $path "version" 2>$null | Out-String) }
    $match = [Regex]::Match($output, "\d+\.\d+(\.\d+)?")
    if ($match.Success) { return $match.Value }
    return $null
}

$script:DownloadTimeoutSeconds = 900
$script:InstallerTimeoutSeconds = 3300

function Start-BoundedProcess {
    param([string]$FilePath, [string[]]$ArgumentList, [string]$WorkingDirectory)

    $process = Start-Process -FilePath $FilePath -ArgumentList $ArgumentList -WorkingDirectory $WorkingDirectory -PassThru -WindowStyle Hidden
    $null = $process.Handle
    if (-not $process.WaitForExit($script:InstallerTimeoutSeconds * 1000)) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
        throw "The installer $FilePath was still running after $($script:InstallerTimeoutSeconds) s and was stopped; it waits for something that never comes / Das Installationsprogramm $FilePath lief nach $($script:InstallerTimeoutSeconds) s noch und wurde gestoppt; es wartet auf etwas, das nicht kommt"
    }
    return $process
}

function Save-VerifiedDownload {
    param([string]$Url, [string]$Sha256, [string]$Destination)

    $ProgressPreference = "SilentlyContinue"
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $Url -OutFile $Destination -UseBasicParsing -TimeoutSec $script:DownloadTimeoutSeconds
    $algorithm = [Security.Cryptography.SHA256]::Create()
    $stream = [IO.File]::OpenRead($Destination)
    try {
        $actual = ([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace("-", "").ToLowerInvariant()
    } finally {
        $stream.Dispose()
        $algorithm.Dispose()
    }
    if ($actual -ne $Sha256) {
        Remove-Item -LiteralPath $Destination -Force
        throw "Checksum mismatch for $Url (expected $Sha256, got $actual)."
    }
}

function New-ScratchDirectory {
    $path = Join-Path ([IO.Path]::GetTempPath()) ("semio-" + [Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $path | Out-Null
    return $path
}

function Remove-ScratchDirectory {
    param([string]$Path)
    $resolved = [IO.Path]::GetFullPath($Path)
    $temporaryRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd([IO.Path]::DirectorySeparatorChar) + [IO.Path]::DirectorySeparatorChar
    if (-not $resolved.StartsWith($temporaryRoot, [StringComparison]::OrdinalIgnoreCase) -or [IO.Path]::GetFileName($resolved) -notmatch '^semio-[0-9a-f]{32}$') { throw "Owned bootstrap scratch directory required" }
    Remove-Item -LiteralPath $resolved -Recurse -Force -ErrorAction SilentlyContinue
}

function Install-PinnedExecutables {
    param($Asset, [string]$Destination, [string[]]$FileNames)

    $scratch = New-ScratchDirectory
    try {
        $archive = Join-Path $scratch "archive.zip"
        Save-VerifiedDownload -Url $Asset.url -Sha256 $Asset.sha256 -Destination $archive
        $staging = Join-Path $scratch "staging"
        Expand-Archive -LiteralPath $archive -DestinationPath $staging -Force
        Ensure-Directory -Path $Destination
        foreach ($name in $FileNames) {
            $found = Get-ChildItem -LiteralPath $staging -Recurse -Filter $name | Select-Object -First 1
            if ($null -eq $found) { throw "The pinned archive $($Asset.url) holds no $name." }
            $target = Join-Path $Destination $name
            Copy-Item -LiteralPath $found.FullName -Destination "$target.partial" -Force
            Move-Item -LiteralPath "$target.partial" -Destination $target -Force
        }
    } finally {
        Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue
    }
}

function Test-DotnetSdkInstalled {
    param([string]$Version)

    $dotnet = Get-FirstCommandPath @("dotnet.exe")
    if (-not $dotnet) { return $false }
    $sdks = & $dotnet "--list-sdks" 2>$null
    return [bool]($sdks | Where-Object { $_ -match ("^" + [Regex]::Escape($Version) + " ") })
}

function Install-PinnedDotnetSdk {
    param([string]$RepoRoot)

    $pin = Join-Path $RepoRoot "global.json"
    if (-not (Test-Path -LiteralPath $pin)) { throw "$pin is missing (source tree incomplete or still replicating); the supervisor retries once it exists." }
    $sdk = (Get-Content -LiteralPath $pin -Raw -Encoding UTF8 | ConvertFrom-Json).sdk.version
    if (-not $sdk) { throw "No SDK version pinned in $pin." }
    $dotnetRoot = Join-Path $env:LOCALAPPDATA "Microsoft\dotnet"
    if (-not (Test-DotnetSdkInstalled -Version $sdk)) {
        $asset = Get-PinnedAsset -Tool "dotnet-install-powershell"
        $scratch = New-ScratchDirectory
        try {
            $installer = Join-Path $scratch "dotnet-install.ps1"
            Save-VerifiedDownload -Url $asset.url -Sha256 $asset.sha256 -Destination $installer
            Write-Step "Installing .NET SDK $sdk..."
            for ($attempt = 1; $attempt -le 3; $attempt++) {
                & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $installer -Version $sdk -InstallDir $dotnetRoot -NoPath | Out-Host
                if ($LASTEXITCODE -eq 0) { break }
                Write-Step ".NET SDK $sdk install attempt $attempt failed with exit code $LASTEXITCODE (arch $env:PROCESSOR_ARCHITECTURE, install dir $dotnetRoot)."
                if ($attempt -eq 3) { throw "dotnet-install failed with exit code $LASTEXITCODE" }
                Start-Sleep -Seconds (5 * $attempt)
            }
        } finally {
            Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    return $dotnetRoot
}

function Invoke-WithRustupInstallLock {
    param([string]$repoRoot, [scriptblock]$Action)
    $policy = (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.RustupInstallation.const
    $previousHome = $env:RUSTUP_HOME
    $previousCargo = $env:CARGO_HOME
    $rustHome = if ($previousHome) { $previousHome } else { Join-HomePath @(".rustup") }
    $cargoHome = if ($previousCargo) { $previousCargo } else { Join-HomePath @(".cargo") }
    if (-not [IO.Path]::IsPathRooted($rustHome)) { $rustHome = Join-Path $repoRoot $rustHome }
    if (-not [IO.Path]::IsPathRooted($cargoHome)) { $cargoHome = Join-Path $repoRoot $cargoHome }
    $rustHome = [IO.Path]::GetFullPath($rustHome)
    $cargoHome = [IO.Path]::GetFullPath($cargoHome)
    Ensure-Directory -Path $rustHome
    $lock = Join-Path $rustHome $policy.lockFile
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $stream = $null
    while ($null -eq $stream) {
        $entry = Get-Item -LiteralPath $lock -Force -ErrorAction SilentlyContinue
        if ($entry -and ($entry.Attributes -band ([IO.FileAttributes]::ReparsePoint -bor [IO.FileAttributes]::Directory))) { throw "A regular Rustup installation lock is required: $lock" }
        $mode = if ($entry) { [IO.FileMode]::Open } else { [IO.FileMode]::CreateNew }
        $access = if ($entry) { [IO.FileAccess]::Read } else { [IO.FileAccess]::ReadWrite }
        try {
            $stream = [IO.File]::Open($lock, $mode, $access, [IO.FileShare]::None)
        } catch {
            $failure = $_.Exception
            while ($failure.InnerException) { $failure = $failure.InnerException }
            $transient = if ($entry) { @(2, 32, 33) } else { @(32, 33, 80, 183) }
            if ($failure -isnot [IO.IOException] -or ($failure.HResult -band 65535) -notin $transient) { throw }
            if ($clock.Elapsed.TotalSeconds -ge [int]$policy.lockWaitSeconds) { throw "Timed out waiting for the Rustup installation lock: $lock" }
            Start-Sleep -Milliseconds 250
        }
    }
    try {
        $env:RUSTUP_HOME = $rustHome
        $env:CARGO_HOME = $cargoHome
        & $Action $stream
    } finally {
        $env:RUSTUP_HOME = $previousHome
        $env:CARGO_HOME = $previousCargo
        $stream.Dispose()
    }
}

function Get-RustToolchainInstallArguments {
    param([string]$repoRoot)
    $config = Join-Path $repoRoot "rust-toolchain.toml"
    $entry = Get-Item -LiteralPath $config -Force -ErrorAction SilentlyContinue
    if (-not $entry -or ($entry.Attributes -band ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint))) {
        throw "ENOENT: no such file or directory, stat '$config' (the checkout is not replicated yet / die Arbeitskopie ist noch nicht repliziert)"
    }
    $text = [IO.File]::ReadAllText($config)
    $name = '[A-Za-z0-9._-]+'
    $channel = [Regex]::Match($text, "(?m)^\s*channel\s*=\s*`"($name)`"")
    if (-not $channel.Success) { throw "$config pins no valid channel / $config legt keinen gültigen Kanal fest." }
    $arguments = [Collections.Generic.List[string]]::new()
    $arguments.AddRange([string[]]@("toolchain", "install", $channel.Groups[1].Value))
    $profile = [Regex]::Match($text, "(?m)^\s*profile\s*=\s*`"($name)`"")
    if ($profile.Success) { $arguments.AddRange([string[]]@("--profile", $profile.Groups[1].Value)) }
    foreach ($row in @(@("components", "-c"), @("targets", "-t"))) {
        $list = [Regex]::Match($text, "(?m)^\s*$($row[0])\s*=\s*\[([^\]]*)\]")
        if (-not $list.Success) { continue }
        foreach ($item in [Regex]::Matches($list.Groups[1].Value, "`"([^`"]*)`"")) {
            if ($item.Groups[1].Value -cnotmatch "\A$name\z") { throw "$config pins an invalid $($row[0]) entry / $config legt einen ungültigen Eintrag fest." }
            $arguments.AddRange([string[]]@($row[1], $item.Groups[1].Value))
        }
    }
    $arguments.Add("--no-self-update")
    return ($arguments -join " ")
}

function Invoke-RustupCommandUnderLock {
    param([IO.FileStream]$Lock, [string]$FilePath, [string]$repoRoot, [switch]$Bootstrap, [string]$Retire)
    $install = if ($Bootstrap -or $Retire) { $null } else { Get-RustToolchainInstallArguments -repoRoot $repoRoot }
    if (-not ("Semio.Bootstrap.RustupProcess" -as [type])) {
        $policy = (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.RustupInstallation.const
        Add-Type -Path (Join-Path $repoRoot $policy.windowsProcess)
    }
    $exit = [Semio.Bootstrap.RustupProcess]::Run($Lock.SafeFileHandle, $FilePath, $repoRoot, [bool]$Bootstrap, $Retire, $install)
    if ($exit -ne 0) { throw "$FilePath failed with exit code $exit" }
}

function Ensure-Rustup {
    param([string]$repoRoot)
    Invoke-WithRustupInstallLock -repoRoot $repoRoot -Action { param($held) Ensure-RustupUnderLock -Lock $held -repoRoot $repoRoot }
}

function Ensure-RustupUnderLock {
    param([IO.FileStream]$Lock, [string]$repoRoot)
    $existing = Get-FirstCommandPath @((Join-Path $env:CARGO_HOME "bin\rustup.exe"), "rustup.exe")
    $rustup = $null
    $found = ""
    try { $rustup = Get-PinnedAsset -Tool "rustup" } catch { if (-not $existing) { throw } }
    if ($existing) {
        if ($null -eq $rustup) { return }
        $found = ""
        try { $found = ((& $existing --version 2>&1 | Select-Object -First 1) -replace '^rustup (\d+(?:\.\d+)*).*$', '$1') } catch { $found = "" }
        if ($found -eq $rustup.version) { return }
    }
    $scratch = New-ScratchDirectory
    try {
        $installer = Join-Path $scratch "rustup-init.exe"
        Save-VerifiedDownload -Url $rustup.url -Sha256 $rustup.sha256 -Destination $installer
        Write-Step "Installing rustup $($rustup.version)..."
        Invoke-RustupCommandUnderLock -Lock $Lock -FilePath $installer -repoRoot $repoRoot -Bootstrap
    } catch {
        if (-not $found) { throw }
        Write-Step "Replacing rustup failed; the installed rustup $found stays in place. / Das Ersetzen von rustup ist fehlgeschlagen; das installierte rustup $found bleibt bestehen."
    } finally {
        Remove-ScratchDirectory -Path $scratch
    }
}

function Get-RustupAttemptToolchain {
    param([string]$repoRoot, [string]$FilePath, [string]$Pattern)
    $config = Join-Path $repoRoot "rust-toolchain.toml"
    $entry = Get-Item -LiteralPath $config -Force -ErrorAction SilentlyContinue
    if (-not $entry -or ($entry.Attributes -band ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint))) { return }
    $oldAutoInstall = $env:RUSTUP_AUTO_INSTALL
    $oldUpdateCheck = $env:RUSTUP_NO_UPDATE_CHECK
    $ErrorActionPreference = "Continue"
    $PSNativeCommandUseErrorActionPreference = $false
    Push-Location -LiteralPath $repoRoot
    try {
        $env:RUSTUP_AUTO_INSTALL = "0"
        $env:RUSTUP_NO_UPDATE_CHECK = "1"
        $selection = ((& $FilePath show active-toolchain 2>&1 | ForEach-Object { $_.ToString() }) -join "`n").TrimEnd()
    } finally {
        $env:RUSTUP_AUTO_INSTALL = $oldAutoInstall
        $env:RUSTUP_NO_UPDATE_CHECK = $oldUpdateCheck
        Pop-Location
    }
    $missingPrefix = "error: override toolchain '"
    $missingSuffix = "' is not installed: the toolchain file at '$config' specifies an uninstalled toolchain"
    $activeSuffix = " (overridden by '$config')"
    $toolchain = if ($selection.StartsWith($missingPrefix, [StringComparison]::Ordinal) -and $selection.EndsWith($missingSuffix, [StringComparison]::Ordinal)) {
        $selection.Substring($missingPrefix.Length, $selection.Length - $missingPrefix.Length - $missingSuffix.Length)
    } elseif ($selection.EndsWith($activeSuffix, [StringComparison]::Ordinal)) {
        $selection.Substring(0, $selection.Length - $activeSuffix.Length)
    }
    if ($toolchain -and [Regex]::IsMatch($toolchain, "\A(?:$Pattern)\z")) { return $toolchain }
}

function Test-RustupAttemptReceipt {
    param([string]$Receipt, [string]$Toolchain)
    $entry = Get-Item -LiteralPath $Receipt -Force -ErrorAction SilentlyContinue
    $kind = [IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint
    return ($entry -and -not ($entry.Attributes -band $kind) -and $entry.Length -eq ($Toolchain.Length + 1) -and [IO.File]::ReadAllText($Receipt) -ceq "$Toolchain`n")
}

# Whether an installed toolchain lacks one of the programs every complete toolchain holds (requiredPrograms), as a half-finished installation does.
function Test-RustupToolchainIncomplete {
    param([string]$Bin, [string]$Programs, [string]$FilePath, [string]$Toolchain)
    if (-not $Programs) { return $false }
    $oldAutoInstall = $env:RUSTUP_AUTO_INSTALL
    $previous = $ErrorActionPreference
    try {
        $env:RUSTUP_AUTO_INSTALL = "0"
        $ErrorActionPreference = "Continue"
        foreach ($program in $Programs.Split(" ", [StringSplitOptions]::RemoveEmptyEntries)) {
            if (-not (Test-Path -LiteralPath (Join-Path $Bin "$program.exe") -PathType Leaf)) { return $true }
            $null = & $FilePath run $Toolchain $program --version 2>&1
            if (-not $?) { return $true }
        }
        return $false
    } finally {
        $env:RUSTUP_AUTO_INSTALL = $oldAutoInstall
        $ErrorActionPreference = $previous
    }
}

function Invoke-PinnedRustupToolchain {
    param([IO.FileStream]$Lock, [string]$FilePath, [string]$repoRoot)
    $policy = (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.RustupInstallation.const
    $owned = $false
    $toolchain = if ($policy.attemptPrefix -and $policy.attemptToolchain) {
        Get-RustupAttemptToolchain -repoRoot $repoRoot -FilePath $FilePath -Pattern $policy.attemptToolchain
    }
    if ($toolchain) {
        $tools = Join-Path $env:RUSTUP_HOME "toolchains"
        $target = Join-Path $tools $toolchain
        $receipt = Join-Path $env:RUSTUP_HOME ($policy.attemptPrefix + $toolchain)
        $toolDirectory = Get-Item -LiteralPath $tools -Force -ErrorAction SilentlyContinue
        $targetEntry = Get-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
        $reparse = [IO.FileAttributes]::ReparsePoint
        $physicalTools = -not $toolDirectory -or ($toolDirectory.PSIsContainer -and -not ($toolDirectory.Attributes -band $reparse))
        if ($physicalTools -and -not ($targetEntry -and ($targetEntry.Attributes -band $reparse))) {
            $bin = Join-Path $target "bin"
            $binEntry = Get-Item -LiteralPath $bin -Force -ErrorAction SilentlyContinue
            if ($targetEntry -and $targetEntry.PSIsContainer -and -not ($binEntry -and ($binEntry.Attributes -band $reparse)) -and (Test-RustupToolchainIncomplete -Bin $bin -Programs $policy.requiredPrograms -FilePath $FilePath -Toolchain $toolchain)) {
                Write-Step "Repairing the incomplete installation of $toolchain... / Unvollstaendige Installation von $toolchain wird repariert..."
                Invoke-RustupCommandUnderLock -Lock $Lock -FilePath $FilePath -repoRoot $repoRoot -Retire $toolchain
                if (Get-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue) { throw "Incomplete Rustup toolchain still exists: $target" }
                $targetEntry = $null
            }
            if (Test-RustupAttemptReceipt -Receipt $receipt -Toolchain $toolchain) {
                $owned = $true
            } elseif (-not $targetEntry -and -not (Get-Item -LiteralPath $receipt -Force -ErrorAction SilentlyContinue)) {
                $stream = [IO.FileStream]::new($receipt, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None, 4096, [IO.FileOptions]::WriteThrough)
                try {
                    $bytes = [Text.Encoding]::ASCII.GetBytes("$toolchain`n")
                    $stream.Write($bytes, 0, $bytes.Length)
                    $stream.Flush($true)
                    $owned = $true
                } finally { $stream.Dispose() }
            }
        }
    }
    $attempts = [Math]::Max(1, [int]$policy.downloadAttempts)
    for ($attempt = 1; $attempt -le $attempts; $attempt++) {
        try { Invoke-RustupCommandUnderLock -Lock $Lock -FilePath $FilePath -repoRoot $repoRoot; break } catch {
            if ($attempt -ge $attempts) { throw }
            $delay = [int]$policy.downloadBackoffSeconds * $attempt
            Write-Step "The toolchain install failed (attempt $attempt of $attempts); retrying in $delay s. / Die Installation der Werkzeugkette ist fehlgeschlagen (Versuch $attempt von $attempts); neuer Versuch in $delay s."
            Start-Sleep -Seconds $delay
        }
    }
    if ($owned -and (Test-RustupAttemptReceipt -Receipt $receipt -Toolchain $toolchain)) {
        [IO.File]::Delete($receipt)
    }
}

function Ensure-RustToolchain {
    param([string]$repoRoot)
    Invoke-WithRustupInstallLock -repoRoot $repoRoot -Action {
        param($held)
        Ensure-RustupUnderLock -Lock $held -repoRoot $repoRoot
        $rustupPath = Get-CommandPathOrThrow -Label "rustup" -Candidates @((Join-Path $env:CARGO_HOME "bin\rustup.exe"), "rustup.exe")
        $previousRustupToolchain = $env:RUSTUP_TOOLCHAIN
        Remove-Item Env:RUSTUP_TOOLCHAIN -ErrorAction SilentlyContinue
        try {
            Invoke-PinnedRustupToolchain -Lock $held -FilePath $rustupPath -repoRoot $repoRoot
        } finally {
            $env:RUSTUP_TOOLCHAIN = $previousRustupToolchain
        }
    }
}

function Get-MsvcInstallation {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) { return $null }
    $paths = & $vswhere -sort -products '*' -property installationPath
    if ($LASTEXITCODE -ne 0) { throw "Visual Studio instance discovery failed / Visual-Studio-Instanzsuche fehlgeschlagen" }
    return $paths | Where-Object { $_ }
}

function Test-MsvcLinker {
    param([string]$Path)
    if (-not $Path) { return $false }
    $tools = Join-Path $Path "VC\Tools\MSVC"
    $architecture = Get-HostArchitecture
    foreach ($version in (Get-ChildItem -LiteralPath $tools -Directory -ErrorAction SilentlyContinue)) {
        if (Test-Path -LiteralPath (Join-Path $version.FullName "bin\Host$architecture\$architecture\link.exe") -PathType Leaf) { return $true }
    }
    return $false
}

function Get-CppBootstrap {
    return (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.MsvcBootstrap.const
}

function Get-CppComponentArguments {
    param($Plan)
    $architecture = Get-HostArchitecture
    $component = $Plan.compilerComponents.$architecture
    if (-not $component) { throw "Native C++ component required for $architecture / Native C++-Komponente für $architecture erforderlich" }
    return @("--add", $Plan.workload, "--add", $component, "--includeRecommended")
}

function Install-CppBuildTools {
    $plan = Get-CppBootstrap
    $scratch = New-ScratchDirectory
    try {
        $installer = Join-Path $scratch $plan.file
        Save-VerifiedDownload -Url $plan.url -Sha256 $plan.sha256 -Destination $installer
        Write-Step "Installing C++ Build Tools bootstrapper release $($plan.release)..."
        $arguments = @("--wait", "--quiet", "--norestart") + @(Get-CppComponentArguments -Plan $plan)
        $result = Start-BoundedProcess -FilePath $installer -ArgumentList $arguments -WorkingDirectory $repoRoot
        if ($result.ExitCode -ne 0 -and $result.ExitCode -ne 3010) { throw "C++ Build Tools bootstrapper failed with exit code $($result.ExitCode)" }
    } finally {
        Remove-ScratchDirectory -Path $scratch
    }
}

function Ensure-CppBuildTools {
    $installations = @(Get-MsvcInstallation)
    foreach ($candidate in $installations) {
        if (Test-MsvcLinker -Path $candidate) { return }
    }
    $installation = $installations | Select-Object -First 1
    if ($installation) {
        $plan = Get-CppBootstrap
        $installer = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\setup.exe"
        if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) { throw "Visual Studio Installer is missing for $installation" }
        $arguments = @("modify", "--installPath", ('"' + $installation + '"')) + @(Get-CppComponentArguments -Plan $plan) + @("--quiet", "--norestart")
        $result = Start-BoundedProcess -FilePath $installer -ArgumentList $arguments -WorkingDirectory $repoRoot
        if ($result.ExitCode -ne 0 -and $result.ExitCode -ne 3010) { throw "C++ Build Tools workload installation failed with exit code $($result.ExitCode)" }
    } else {
        Install-CppBuildTools
    }
    foreach ($candidate in (Get-MsvcInstallation)) {
        if (Test-MsvcLinker -Path $candidate) { return }
    }
    throw "The required native MSVC linker is missing after C++ Build Tools setup / Der native MSVC-Linker fehlt nach der Installation der C++-Buildtools"
}

function Install-RustProfile {
    param([string]$repoRoot)
    Ensure-CppBuildTools
    Ensure-RustToolchain -repoRoot $repoRoot
}

function Install-LauncherSeed {
    param([string]$RepoRoot, [string]$Target)
    $node = Get-CommandPathOrThrow -Label "Node.js" -Candidates @("node.exe")
    Invoke-RepoCommand -FilePath $node -ArgumentList @($script:LauncherInstall, $Target) -WorkingDirectory $RepoRoot
}

function Publish-ColdLauncherSeed {
    param([string]$SeedDirectory)
    $source = Join-Path $SeedDirectory "repo.exe"
    $target = Join-Path $script:LauncherBin "repo.exe"
    $staged = $null
    try {
        Ensure-Directory -Path $script:LauncherBin
        $staged = Join-Path $script:LauncherBin (".seed-" + [Guid]::NewGuid().ToString("N") + ".exe")
        Copy-Item -LiteralPath $source -Destination $staged -Force
        Move-Item -LiteralPath $staged -Destination $target -Force
        Write-Step "The launcher seed is published at $target so the readiness supervisor and fleet requests find a repo binary before the dependency stage ends."
    } catch {
        if ($staged) { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
        Write-Step "The launcher seed could not be published at $target ($($_.Exception.Message)); the installed repo command stays the only one."
    }
}

function Test-PinnedNodeDirectory {
    param([string]$Directory, [string]$Version, $Policy)

    $executable = Join-Path $Directory $Policy.executable
    if (-not (Test-Path -LiteralPath $executable -PathType Leaf) -or
        -not (Test-Path -LiteralPath (Join-Path $Directory $Policy.npm) -PathType Leaf)) { return $false }
    $reported = (& $executable "--version" | Out-String).Trim()
    return ($LASTEXITCODE -eq 0 -and $reported -ceq "v$Version")
}

function Install-PinnedNode {
    param([string]$RepoRoot)

    $manifest = Get-Content -LiteralPath (Join-Path $RepoRoot "package.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    $policy = (Get-Content -LiteralPath $script:PinsFile -Raw -Encoding UTF8 | ConvertFrom-Json).definitions.WindowsNodeInstallation.const
    $asset = Get-PinnedAsset -Tool "node"
    if ($manifest.engines.node -cne $asset.version -or $asset.version -notmatch $policy.versionPattern) {
        throw "The Node.js pin $($asset.version) in $script:PinsFile differs from package.json engines.node $($manifest.engines.node); update the pin."
    }
    $appData = [Environment]::GetEnvironmentVariable($policy.environment, "Process")
    if ($appData -notmatch '^[A-Za-z]:[/\\]') { throw "An absolute Windows LocalAppData directory is required for the pinned Node.js installation." }
    $parent = $appData
    foreach ($name in $policy.directories) { $parent = Join-Path $parent $name }
    $destination = Join-Path $parent "$($policy.versionPrefix)$($asset.version)"
    if (-not (Test-Path -LiteralPath $destination)) {
        Write-Step "Installing Node.js $($asset.version)..."
        Ensure-Directory -Path $parent
        $scratch = Join-Path $parent (".prepare-" + [Guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Path $scratch | Out-Null
        try {
            $archive = Join-Path $scratch "archive.zip"
            Save-VerifiedDownload -Url $asset.url -Sha256 $asset.sha256 -Destination $archive
            Expand-Archive -LiteralPath $archive -DestinationPath $scratch -Force
            $candidate = Join-Path $scratch "node-v$($asset.version)-win-$(Get-HostArchitecture)"
            if (-not (Test-PinnedNodeDirectory $candidate $asset.version $policy)) { throw "The pinned Node.js archive must contain Node.js $($asset.version) and npm." }
            try { [IO.Directory]::Move($candidate, $destination) }
            catch { if (-not (Test-Path -LiteralPath $destination -PathType Container)) { throw } }
        } finally {
            Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    if (-not (Test-PinnedNodeDirectory $destination $asset.version $policy)) { throw "Pinned Node.js $($asset.version) and npm are required at $destination." }
    $script:VerifiedNodeDirectory = $destination
    Write-Step "Verified Node.js $($asset.version) at $(Join-Path $destination $policy.executable)."
    return $destination
}

function Install-PinnedToolchain {
    param([string]$RepoRoot)

    $paths = @()

    $paths += Install-PinnedNode -RepoRoot $RepoRoot

    $uv = Get-PinnedAsset -Tool "uv"
    $installedUv = Get-InstalledVersion "uv.exe"
    $uvBin = Join-HomePath @(".local", "bin")
    if ($null -eq $installedUv -or [version]$installedUv -lt [version]$uv.version -or -not (Get-FirstCommandPath @("uvx.exe"))) {
        Write-Step "Installing uv $($uv.version)..."
        Install-PinnedExecutables -Asset $uv -Destination $uvBin -FileNames @("uv.exe", "uvx.exe")
    }
    if (-not (Test-Path -LiteralPath (Join-Path $uvBin "uv.exe")) -or -not (Test-Path -LiteralPath (Join-Path $uvBin "uvx.exe"))) {
        foreach ($uvName in @("uv.exe", "uvx.exe")) {
            $uvFound = Get-FirstCommandPath @($uvName)
            if ($uvFound) { $paths += (Split-Path -Parent $uvFound) }
        }
    }

    Ensure-Rustup -repoRoot $RepoRoot
    $paths += (Install-PinnedDotnetSdk -RepoRoot $RepoRoot)
    return $paths
}

function Install-UvTool {
    param(
        [string]$ToolName,
        [string]$UvPath
    )

    $toolPath = Join-HomePath @(".local", "bin", "$ToolName.exe")
    $arguments = @("tool", "install", "--upgrade", $ToolName)
    if (Test-Path -LiteralPath $toolPath) {
        $arguments = @("tool", "upgrade", $ToolName)
    }

    Invoke-RepoCommand -FilePath $UvPath -ArgumentList $arguments -WorkingDirectory (Get-RepoRoot)
}

function Test-WindowsLongPathsEnabled {
    $setting = Get-ItemProperty -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name "LongPathsEnabled" -ErrorAction SilentlyContinue
    return ($null -ne $setting) -and ($setting.LongPathsEnabled -eq 1)
}

function Write-WindowsLongPathsGuidance {
    if (Test-WindowsLongPathsEnabled) {
        Write-Step "Windows long paths (LongPathsEnabled) are enabled."
        return
    }
    $enable = 'New-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name LongPathsEnabled -Value 1 -PropertyType DWORD -Force'
    Write-Warning "[en] Windows long paths are disabled. This repository's fixtures and Rust build outputs reach 240+ characters below the clone root, and Python, CMake and every other tool that relies on this switch fail past 260. Run once in an elevated PowerShell, then open a new terminal: $enable"
    Write-Warning "[de] Lange Windows-Pfade sind deaktiviert. Fixtures und Rust-Build-Ausgaben dieses Repositorys erreichen unterhalb des Klon-Verzeichnisses 240+ Zeichen, und Python, CMake und jedes andere Werkzeug, das auf diesen Schalter angewiesen ist, scheitern ab 260. Einmal in einer PowerShell mit Administratorrechten ausführen und danach ein neues Terminal öffnen: $enable"
}

function Set-RepoLocalGitConfig {
    param([string]$RepoRoot)

    $gitPath = Get-FirstCommandPath @("git.exe", "git")
    if (-not $gitPath) {
        Write-Step "git is not on PATH yet; workspace:setup applies the repo-local git settings."
        return
    }
    foreach ($setting in @(@("core.symlinks", "true"), @("core.longpaths", "true"))) {
        & $gitPath -C $RepoRoot config --local $setting[0] $setting[1]
        if ($LASTEXITCODE -ne 0) { throw "git config --local $($setting[0]) failed" }
    }
}

function Write-WindowsReadinessFacts {
    param([string]$RepoRoot)

    $gitPath = Get-FirstCommandPath @("git.exe", "git")
    $gitLongPaths = if ($gitPath) { (& $gitPath -C $RepoRoot config --local --get core.longpaths 2>$null | Out-String).Trim() } else { "" }
    Write-Step ("[readiness] LongPathsEnabled={0} core.longpaths={1} elevated={2} rootLength={3}" -f (Test-WindowsLongPathsEnabled), $gitLongPaths, (Test-ElevatedSession), $RepoRoot.Length)
}

function Remove-DanglingDependencyLinks {
    param([string]$RepoRoot)

    $probes = @((Join-Path $RepoRoot "node_modules"), (Join-Path $RepoRoot "🧰️framework\🛍️products\🦑️repo\node_modules"))
    $isDangling = {
        param($Item)
        $Item -and $Item.LinkType -and -not (Test-Path -LiteralPath $Item.FullName)
    }
    $anyDangling = $false
    foreach ($probe in $probes) {
        $item = Get-Item -LiteralPath $probe -Force -ErrorAction SilentlyContinue
        if (& $isDangling $item) { $anyDangling = $true }
    }
    if (-not $anyDangling) { return }
    $storePrefix = (Join-Path $RepoRoot ".cache\b\d\m\j") + [System.IO.Path]::DirectorySeparatorChar
    $removed = 0
    $skipped = @((Join-Path $RepoRoot ".cache"), (Join-Path $RepoRoot ".git"), (Join-Path $RepoRoot ".🧬semio"))
    $pending = New-Object System.Collections.Generic.Stack[string]
    $pending.Push($RepoRoot)
    while ($pending.Count -gt 0) {
        $directory = $pending.Pop()
        foreach ($entry in (Get-ChildItem -LiteralPath $directory -Force -Directory -ErrorAction SilentlyContinue)) {
            if ($skipped -contains $entry.FullName) { continue }
            if ($entry.LinkType) {
                if ($entry.Name -ne "node_modules" -or (Test-Path -LiteralPath $entry.FullName)) { continue }
                $target = [string](@($entry.Target)[0])
                if (-not [System.IO.Path]::IsPathRooted($target)) { $target = [System.IO.Path]::GetFullPath((Join-Path $directory $target)) }
                if (-not $target.StartsWith($storePrefix, [System.StringComparison]::OrdinalIgnoreCase) -or -not $target.EndsWith("node_modules", [System.StringComparison]::OrdinalIgnoreCase)) { continue }
                try { $entry.Delete(); $removed += 1 } catch { }
                continue
            }
            $pending.Push($entry.FullName)
        }
    }
    if ($removed -gt 0) {
        Write-Step "Removed $removed dangling node_modules links into a dependency store generation that no longer exists; the dependencies stage links them again. / $removed verwaiste node_modules-Verknüpfungen in eine nicht mehr vorhandene Generation des Abhängigkeitsspeichers entfernt; die Stufe dependencies verknüpft sie neu."
    }
}

function Stop-RepoPythonProcesses {
    param([string]$RepoRoot, [switch]$Consent)

    $repoVenvRoots = @(@(
        (Join-Path $RepoRoot ".venv"),
        (Join-Path $RepoRoot "coda\assistant\.venv")
    ) | Where-Object { Test-Path -LiteralPath $_ } | ForEach-Object { (Resolve-Path $_).Path.TrimEnd("\") + "\" })

    if ($repoVenvRoots.Count -eq 0) {
        return
    }

    $pythonProcesses = Get-CimInstance Win32_Process -Filter "Name = 'python.exe' OR Name = 'pythonw.exe'" -ErrorAction SilentlyContinue
    foreach ($process in $pythonProcesses) {
        $executablePath = $process.ExecutablePath
        if (-not $executablePath) {
            continue
        }

        foreach ($venvRoot in $repoVenvRoots) {
            if (-not $executablePath.StartsWith($venvRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
                continue
            }
            if (-not $Consent) {
                Write-Warning "Repo-local Python process $($process.ProcessId) ($executablePath) locks the virtual environment. Close it, or rerun the bootstrap with -StopRepoPython to stop exactly the processes running from $venvRoot."
                break
            }
            Write-Step "Stopping repo-local Python process $($process.ProcessId) from $executablePath to refresh the virtual environment."
            Stop-Process -Id $process.ProcessId -ErrorAction Stop
            break
        }
    }
}

#endregion 🔧️Helpers

if ($PSBoundParameters.ContainsKey("Destination")) {
    if ($Command -ne "launcher") { throw "Destination requires launcher / Destination erfordert launcher" }
    $Destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
}
$repoRoot = Get-RepoRoot
Set-Location $repoRoot
$script:PinsFile = Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\🔩️native\🥾️bootstrap\🧬️schema\🔣️.json"
$script:LauncherInstall = Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\🚀️launcher\📥️install\🟨️.mjs"
$script:LauncherBin = Join-Path $env:LOCALAPPDATA "semio\launcher\bin"
if ($Command -eq "node") {
    $env:SEMIO_WORKSPACE_ROOT = $repoRoot
    Refresh-CurrentProcessPath
    Set-UserPathPriority -PreferredEntries @(Install-PinnedNode -RepoRoot $repoRoot)
    Refresh-CurrentProcessPath
    Write-Step "Pinned Node.js is ready."
    exit 0
}
if ($Command -eq "rust-toolchain") {
    Ensure-RustToolchain -repoRoot $repoRoot
    exit 0
}
if ($Command -eq "rust") {
    $env:SEMIO_WORKSPACE_ROOT = $repoRoot
    Refresh-CurrentProcessPath
    Install-RustProfile -repoRoot $repoRoot
    Set-UserPathPriority -PreferredEntries @((Join-HomePath @(".cargo", "bin")))
    Write-Step "Pinned Rust and the native C++ toolchain are ready."
    exit 0
}
if ($Command -eq "launcher") {
    $env:SEMIO_WORKSPACE_ROOT = $repoRoot
    Refresh-CurrentProcessPath
    $null = Install-PinnedNode -RepoRoot $repoRoot
    Refresh-CurrentProcessPath
    Install-RustProfile -repoRoot $repoRoot
    if (-not $Destination) { $Destination = $script:LauncherBin }
    Install-LauncherSeed -RepoRoot $repoRoot -Target $Destination
    exit 0
}
Set-RepoLocalGitConfig -RepoRoot $repoRoot
Write-WindowsLongPathsGuidance
Write-WindowsReadinessFacts -RepoRoot $repoRoot
$env:SEMIO_WORKSPACE_ROOT = $repoRoot
Refresh-CurrentProcessPath

#region 🧰️MachineInstall
if (-not $SkipMachineInstall) {
    Sync-WingetPackage -Id "Git.Git" -Label "Git"
    Sync-WingetPackage -Id "GitHub.GitLFS" -Label "Git LFS"
    Sync-WingetPackage -Id "GitHub.cli" -Label "GitHub CLI"
    Sync-WingetPackage -Id "BurntSushi.ripgrep.MSVC" -Label "ripgrep"
    Sync-WingetPackage -Id "jqlang.jq" -Label "jq"
    Sync-WingetPackage -Id "SQLite.SQLite" -Label "SQLite"
    Sync-WingetPackage -Id "Python.Python.3.14" -Label "Python 3.14"
    $debuggerPolicyPath = Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\💻️client\🛠️developer-tools\🧬️schema\🔣️.json"
    $debuggerPolicy = (Get-Content -LiteralPath $debuggerPolicyPath -Raw | ConvertFrom-Json).'$defs'.NativeDebuggerSetupPolicy.const.windows
    Sync-WingetPackage -Id $debuggerPolicy.pythonPackage -Label "LLDB Python Runtime" -AdditionalArguments @("--version", $debuggerPolicy.pythonVersion, "--scope", "user", "--location", (Join-Path $env:LOCALAPPDATA $debuggerPolicy.pythonDirectory), "--override", $debuggerPolicy.pythonOptions.Replace("{pythonRoot}", (Join-Path $env:LOCALAPPDATA $debuggerPolicy.pythonDirectory)))
    Sync-WingetPackage -Id $debuggerPolicy.llvmPackage -Label "LLVM Native Debugger" -AdditionalArguments @("--version", $debuggerPolicy.llvmVersion, "--scope", "machine", "--location", (Join-Path $env:ProgramFiles $debuggerPolicy.llvmDirectory))
    Sync-WingetPackage -Id "Microsoft.DotNet.SDK.9" -Label ".NET SDK 9.0"
    Sync-WingetPackage -Id "Microsoft.DotNet.SDK.10" -Label ".NET SDK 10.0"
    Ensure-CppBuildTools
    Sync-WingetPackage -Id "f3d-app.f3d" -Label "F3D"
    $pinnedPaths = Install-PinnedToolchain -RepoRoot $repoRoot
    Set-UserPathPriority -PreferredEntries (@($pinnedPaths) + @(
        (Join-Path $env:LOCALAPPDATA "Programs\Python\Python314\Scripts"),
        (Join-Path $env:LOCALAPPDATA "Programs\Python\Python314"),
        (Join-Path $env:LOCALAPPDATA "Programs\Python\Launcher"),
        (Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Links"),
        (Join-HomePath @(".local", "bin")),
        (Join-HomePath @(".cargo", "bin"))
    ))
    Refresh-CurrentProcessPath
    Set-RepoLocalGitConfig -RepoRoot $repoRoot
}
#endregion 🧰️MachineInstall

#region 🗂️UserState
@(
    (Join-HomePath @(".claude")),
    (Join-HomePath @(".codex")),
    (Join-HomePath @(".config", "gh")),
    (Join-HomePath @(".config", "openai")),
    (Join-HomePath @(".cargo")),
    (Join-HomePath @(".config", "F3D"))
) | ForEach-Object { Ensure-Directory -Path $_ }

$playwrightPath = Join-Path $repoRoot ".🧬semio\🦑️repo\⚡️cache\tools\ms-playwright"
Ensure-Directory -Path $playwrightPath
Set-UserEnvironmentVariable -Name "DEVCONTAINER" -Value "false"
Set-UserEnvironmentVariable -Name "VCPKG_ROOT" -Value (Join-Path $repoRoot ".🧬semio\🦑️repo\⚡️cache\vcpkg")
Set-UserEnvironmentVariable -Name "CMAKE_PRESET" -Value "windows-prototype"
Set-UserEnvironmentVariable -Name "DOTNET_CLI_TELEMETRY_OPTOUT" -Value "1"
Set-UserEnvironmentVariable -Name "PLAYWRIGHT_BROWSERS_PATH" -Value $playwrightPath
#endregion 🗂️UserState

#region 🌐️GlobalCliInstall
if (-not $SkipGlobalCliInstall) {
    Refresh-CurrentProcessPath
    $uvPath = Get-CommandPathOrThrow -Label "uv" -Candidates @("uv.exe")

    Install-UvTool -ToolName "ruff" -UvPath $uvPath
    Ensure-RustToolchain -repoRoot $repoRoot
}
#endregion 🌐️GlobalCliInstall

#region 🧱️RepoBootstrap
if (-not $SkipRepoBootstrap -and $env:SKIP_REPO_BOOTSTRAP -ne "1") {
    Refresh-CurrentProcessPath
    Remove-DanglingDependencyLinks -RepoRoot $repoRoot
    $nodePath = Get-CommandPathOrThrow -Label "Node.js" -Candidates @("node.exe")
    $nativeHold = Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\📚️library\🏗️build\✋️holds\📤️publication\⌨️command\🟦️.ts"
    $byHand = @(if ($InstallDespiteHold) { "--install-despite-hold" })
    & $nodePath $nativeHold $repoRoot @byHand
    if ($LASTEXITCODE -ne 0) { throw "The native repository command is not installed on this machine (see the line above). / Der native Repository-Befehl wird auf diesem Rechner nicht installiert (siehe die Zeile darüber)." }
    $verifier = Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\💻️client\🔌️mcp\📥️installation\✅️verification\🟨️.mjs"
    $bootstrapRepo = & $nodePath $verifier
    if ($LASTEXITCODE -ne 0) { $bootstrapRepo = $null }
    if (-not [string]::IsNullOrEmpty($bootstrapRepo)) {
        & $bootstrapRepo --help *> $null
        if ($LASTEXITCODE -ne 0) {
            Write-Step "The installed native repository command cannot run; rebuilding it from the checkout."
            $bootstrapRepo = $null
        }
    }
    $publishedLauncher = Join-Path $script:LauncherBin "repo.exe"
    if ((Test-Path -LiteralPath $publishedLauncher -PathType Leaf) -and ((& $nodePath $verifier --launcher $publishedLauncher) -eq "stale")) {
        Write-Step "Refreshing the published native repo launcher for this checkout."
        $parkedLauncher = $publishedLauncher + ".stale"
        Move-Item -LiteralPath $publishedLauncher -Destination $parkedLauncher -Force
        try {
            Install-LauncherSeed -RepoRoot $repoRoot -Target $script:LauncherBin
            Remove-Item -LiteralPath $parkedLauncher -Force -ErrorAction SilentlyContinue
        } catch {
            Move-Item -LiteralPath $parkedLauncher -Destination $publishedLauncher -Force
            throw
        }
    }
    Stop-RepoPythonProcesses -RepoRoot $repoRoot -Consent:$StopRepoPython
    $cold = [string]::IsNullOrEmpty($bootstrapRepo)
    $seedDirectory = $null
    $previousPath = $env:Path
    try {
        if ($cold) {
            if ($SkipGlobalCliInstall) { Ensure-RustToolchain -repoRoot $repoRoot }
            $seedDirectory = New-ScratchDirectory
            Install-LauncherSeed -RepoRoot $repoRoot -Target $seedDirectory
            $bootstrapRepo = Join-Path $seedDirectory "repo.exe"
            Publish-ColdLauncherSeed -SeedDirectory $seedDirectory
            $env:Path = $seedDirectory + ";" + $env:Path
        } else {
            Write-Step "Reusing the verified native repository command."
            $script:VerifiedRepoDirectory = Split-Path -Parent $bootstrapRepo
            Refresh-CurrentProcessPath
        }
        Invoke-RepoCommand -FilePath $bootstrapRepo -ArgumentList @("dependencies", "ensure") -WorkingDirectory $repoRoot
        if ($InstallDespiteHold) {
            Invoke-RepoCommand -FilePath $bootstrapRepo -ArgumentList @("run", "repo-mcp:build", "--configuration=release") -WorkingDirectory $repoRoot
            $previousMode = $env:SEMIO_BUILD_MODE
            try {
                $env:SEMIO_BUILD_MODE = "release"
                Invoke-RepoCommand -FilePath $bootstrapRepo -ArgumentList (@((Join-Path $repoRoot "🧰️framework\🛍️products\🦑️repo\🔨️modules\💻️client\🔌️mcp\📜️script.ts"), "install") + $byHand) -WorkingDirectory $repoRoot
            } finally {
                $env:SEMIO_BUILD_MODE = $previousMode
            }
        } else {
            Invoke-RepoCommand -FilePath $bootstrapRepo -ArgumentList @("run", "repo-mcp:install") -WorkingDirectory $repoRoot
        }
    } finally {
        if ($seedDirectory) {
            $env:Path = $previousPath
            Remove-ScratchDirectory -Path $seedDirectory
        }
    }
    $publicExecutable = & $nodePath $verifier
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrEmpty($publicExecutable)) { throw "Verified native repo installation generation required." }
    $publicDirectory = Split-Path -Parent $publicExecutable
    $script:VerifiedRepoDirectory = $publicDirectory
    Refresh-CurrentProcessPath
    $repoPath = Get-CommandPathOrThrow -Label "repo" -Candidates @("repo.exe")
    if ([IO.Path]::GetFullPath($repoPath) -ine [IO.Path]::GetFullPath($publicExecutable)) { throw "Current process PATH must select the installed native repository command." }
    Invoke-RepoCommand -FilePath $repoPath -ArgumentList @("--help") -WorkingDirectory $repoRoot
    if ($env:REPO_BOOTSTRAP_INSTALL_ONLY -eq "1") {
        Write-Step "Native repository command installed (REPO_BOOTSTRAP_INSTALL_ONLY=1)."
    } else {
    Invoke-RepoCommand -FilePath $repoPath -ArgumentList @("dependencies", "sync", "--all") -WorkingDirectory $repoRoot
    Invoke-RepoCommand -FilePath $repoPath -ArgumentList @("run", "workspace:setup") -WorkingDirectory $repoRoot
    try {
        New-Item -ItemType Directory -Force -Path (Join-Path $repoRoot ".cache/rustc-gate") | Out-Null
        Invoke-RepoCommand -FilePath "rustc" -ArgumentList @("--edition", "2024", "-O", "--crate-name", "rustc_gate", "-o", ".cache/rustc-gate/rustc-gate.exe", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚦️rustc-gate/🦀️.rs") -WorkingDirectory $repoRoot
    } catch {
        Write-Step "The rustc admission gate did not compile; plain cargo commands fail until: bun <repo>/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚦️rustc-gate/🚀️ensure/🟦️.ts"
    }
    try {
        Invoke-RepoCommand -FilePath $repoPath -ArgumentList @("run", "@semio-tech/repo-developer-tools:setup-debugger") -WorkingDirectory $repoRoot
    } catch {
        Write-Step "Native debugger setup needs noninteractive install privileges or a working LLDB already on PATH. Setup continues."
    }
    }
}
#endregion 🧱️RepoBootstrap



#region 🎬️Playwright
if (-not $SkipPlaywrightInstall) {
    Refresh-CurrentProcessPath
    $playwrightCli = Join-Path $repoRoot "node_modules\playwright\cli.js"
    if (Test-Path -LiteralPath $playwrightCli -PathType Leaf) {
        $nodePath = Get-CommandPathOrThrow -Label "node" -Candidates @("node.exe")
        Invoke-RepoCommand -FilePath $nodePath -ArgumentList @($playwrightCli, "install", "chromium") -WorkingDirectory $repoRoot
    } else {
        Write-Step "Playwright is not installed; skipping the Chromium browser."
    }
}
#endregion 🎬️Playwright

Write-WindowsLongPathsGuidance
Write-Step "Native bootstrap complete. Open a new shell to pick up the persisted PATH/env vars."
