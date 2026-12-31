#!/bin/sh
# 🧳️ One wasm component of play as a carried release build. Usage, from the checkout root: carried-component.sh <worker> <source folder or digest> <workspace> <crate> <log> <output folder>
# CARRIED_MEMORY sets the memory in MB (3,072 without it), CARRIED_SECONDS the time budget (45 minutes without it). Never falls back to this computer.
export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
repo --language=en fleet run --on "$1" --memory="${CARRIED_MEMORY:-3072}" --seconds="${CARRIED_SECONDS:-2700}" cargo carried --platform=darwin-arm64 --source="$2" --action=build --configuration=release --target=wasm32-wasip2 --parallelism=1 --lib "--packages=$4" --output="$6" "$3" < /dev/null > "$5" 2>&1
r=$?; echo "EXIT $r" >> "$5"; exit $r
