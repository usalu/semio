#!/bin/sh
# 🧵️ The native lane repair of lean-builds as one carried test job on g1-m10 (its own line, 31 December, 15:31), watched. Usage, from the checkout root on the hub, after the cache proof: sh lane-repair.sh
R=$HOME/.local/share/semio/rce-logs/20261231; export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
python3 -I "$HOME/.local/share/semio/rce-watch/one-watched-job.py" g1-m10 2560 29 26 20 "$R/lane-repair.log" -- repo --language=en fleet run --on g1-m10 --memory=2560 --seconds=1500 cargo carried --platform=darwin-arm64 --source="$HOME/.local/share/semio/lane-repair-carried-source-2026-12-31" --action=test --configuration=prototype --parallelism=1 --packages=semio-framework-repo-cargo-lanes,semio-framework-repo-cargo-unit-hashes . > "$R/lane-repair.out" 2>&1
echo "EXIT $?"; tail -n 3 "$R/lane-repair.log"; grep -aE "test result|FAILED|^error|\.\.\. FAILED|finished on|unit cache|tokens" "$R/lane-repair.out" | cut -c1-220 | sort | uniq -c | head -40
