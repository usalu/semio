#!/bin/bash
# 🔏️ Lets Cargo resolve every stale Cargo.lock after manifest edits, workspace crates only, and reports the external versions that moved. Usage: refresh-locks.sh <minutes>
cd "$(dirname "$0")/../../../../../../.." || exit 1
ticket="$(dirname "$0")"; case "$ticket" in /*) ;; *) ticket="$PWD/$ticket";; esac
externals() { awk '/^\[\[package\]\]/{n="";v=""} /^name = /{n=$3} /^version = /{v=$3} /^source = /{print n,v}' "$1" | sort; }
python3 "$ticket/stale-locks.py" "$PWD" "$1" | grep 'Cargo.lock$' | while read -r lock; do
  before="$(externals "$lock")"
  output="$(SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$PWD/$(dirname "$lock")/Cargo.toml" 2>&1 < /dev/null)"; status=$?
  moved="$(diff <(echo "$before") <(externals "$lock") | grep -E '^[<>]' | tr '\n' ' ')"
  echo "$(date +%T) exit $status $lock ${moved:+moved: $moved}"
  [ $status = 0 ] || echo "$output" | grep -E '^error' -A6 | head -9
done
python3 "$ticket/stale-locks.py" "$PWD" "$1" | tail -1
