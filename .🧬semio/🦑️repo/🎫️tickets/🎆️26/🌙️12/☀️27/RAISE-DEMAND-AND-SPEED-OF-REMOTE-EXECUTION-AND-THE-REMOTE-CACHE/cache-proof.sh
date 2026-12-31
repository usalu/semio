#!/bin/sh
# ♻️ One tiny carried wasm build (play's source, two crates, its build script prints what the compiler knows of the cache) on an open machine, watched by one-watched-job.py. Sent twice it must compile first and restore the second time. Usage, from the checkout root on the hub: sh cache-proof.sh <machine> <number of the run> [<digest>]
W=$1; N=$2; D=${3:-64d0bb33ac9a27792938684af1656033f1b3b4179a1010c24c1074392efaaebd}; R=$HOME/.local/share/semio/rce-logs/20261231; O=$HOME/.local/share/semio/cache-proof-out-$N; L=$R/cache-proof-$N.out
export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
python3 -I "$HOME/.local/share/semio/rce-watch/one-watched-job.py" "$W" 2048 27 26 3 "$R/cache-proof-$N.log" -- repo --language=en fleet run --on "$W" --memory=2048 --seconds=300 cargo carried --platform=darwin-arm64 --source="$D" --action=build --configuration=release --target=wasm32-wasip2 --parallelism=1 --lib --packages=semio-wasm-return --output="$O" . > "$L" 2>&1
echo "EXIT $?"
cat "$L" "$O/cargo.log" 2>/dev/null | grep -aoE "ENV [A-Z_]+=.{0,110}" | sort -u
cat "$L" "$O/cargo.log" 2>/dev/null | grep -aE "Compiling|Finished|building in lane|Compiler pool|tokens|budget|unit cache|asking|grown|not there|fault|error|finished on" | cut -c1-240 | sort -u | head -30
