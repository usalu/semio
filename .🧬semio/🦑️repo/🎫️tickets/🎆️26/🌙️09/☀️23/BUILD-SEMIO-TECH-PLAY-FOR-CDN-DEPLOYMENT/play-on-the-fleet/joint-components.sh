#!/bin/sh
# 🧺️ Several components of one workspace as ONE carried release build that also describes each. Usage, from the checkout root: joint-components.sh <worker> <source folder or digest> <workspace> <crate,crate,…> <log> <output folder>
# CARRIED_MEMORY sets the memory in MB (6,600 without it: a wasm library without a measured peak is planned with 6,144), CARRIED_SECONDS the time budget (one hour without it; a job that hits it returns nothing). Needs the joint-job stage on the worker. Never falls back to this computer.
export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
repo --language=en fleet run --on "$1" --memory="${CARRIED_MEMORY:-6600}" --seconds="${CARRIED_SECONDS:-3600}" cargo carried --platform=darwin-arm64 --source="$2" --action=build --configuration=release --target=wasm32-wasip2 --lib "--packages=$4" --artifact-tool=plugin-describe --output="$6" "$3" < /dev/null > "$5" 2>&1
r=$?; echo "EXIT $r" >> "$5"; exit $r
