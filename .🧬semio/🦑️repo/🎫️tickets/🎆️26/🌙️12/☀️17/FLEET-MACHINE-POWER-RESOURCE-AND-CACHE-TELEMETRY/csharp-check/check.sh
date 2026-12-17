#!/usr/bin/env bash
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
export DOTNET_CLI_TELEMETRY_OPTOUT=1
export NUGET_PACKAGES="$DIR/🗑️generated/nuget"
cd "$DIR"
time /Users/ueli/.local/bin/dotnet build check.csproj -nologo -v q
