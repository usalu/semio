#!/bin/sh
# ♻️ The source of the priority proof (two native crates and a test) as a carried test job on an open machine; sent twice, the second must restore the library crates. Usage, from the checkout root on the hub: sh cache-native.sh <machine> <number of the run>
W=$1; N=$2; R=$HOME/.local/share/semio/rce-logs/20261231; D=$(cat "$R/nice-proof.digest"); O=$HOME/.local/share/semio/cache-native-out-$N; L=$R/cache-native-$N.out
export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
python3 -I "$HOME/.local/share/semio/rce-watch/one-watched-job.py" "$W" 2048 27 26 3 "$R/cache-native-$N.log" -- repo --language=en fleet run --on "$W" --memory=2048 --seconds=300 cargo carried --platform=darwin-arm64 --source="$D" --action=test --configuration=prototype --parallelism=1 --packages=semio-nice-seen --output="$O" . > "$L" 2>&1
echo "EXIT $?"; grep -hE "started|ended|LIMIT" "$R/cache-native-$N.log"
cat "$L" "$O/cargo.log" 2>/dev/null | grep -aE "Compiling|Finished|building in lane|budget|admission\]|capacity\]|unit cache|asking|grown|finished on|test result" | cut -c1-230 | sort -u | head -24
