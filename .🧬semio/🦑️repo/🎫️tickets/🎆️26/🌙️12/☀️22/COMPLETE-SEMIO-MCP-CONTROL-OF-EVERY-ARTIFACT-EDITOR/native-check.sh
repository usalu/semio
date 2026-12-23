#!/bin/sh
# 🦀️ Compile check of all crates of this ticket with plain Cargo: sh native-check.sh <round> [framework|plugins|hub ...]. Logs: 🗑️generated/shared/native-<round>-<stage>.log
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
O="$T/🗑️generated/shared"; n=$1; shift
packages() { while read -r crate; do printf -- '-p %s ' "$crate"; done < "$1"; }
stages="${*:-framework}"
for stage in $stages; do
  case $stage in
    framework) set -- --tests ;;
    plugins) python3 "$T/native-plugins.py" "$n"; tail -1 "$O/native-$n-plugins.txt"; continue ;;
    hub) set -- --manifest-path "🌎️hub/Cargo.toml" --all-targets ;;
  esac
  sh "$T/native-cargo.sh" check --offline --keep-going --jobs 5 "$@" $(packages "$T/crates-$stage.txt") > "$O/native-$n-$stage.log" 2>&1
  code=$?
  echo "$(date +%H:%M:%S) native $n $stage exit $code crates $(grep -cE '^ +(Checking|Compiling)' "$O/native-$n-$stage.log") errors $(grep -cE '^error(\[|:)' "$O/native-$n-$stage.log")" | tee -a "$O/rounds.txt"
done
