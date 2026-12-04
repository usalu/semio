# SPDX-License-Identifier: AGPL-3.0-only

[CmdletBinding()]
param([ValidateNotNullOrEmpty()][string]$Destination)

$ErrorActionPreference = "Stop"
$bootstrap = Join-Path $PSScriptRoot "../../🔩️native/🥾️bootstrap/🔵️.ps1"
& $bootstrap -Command launcher @PSBoundParameters
exit $LASTEXITCODE
