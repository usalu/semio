#!/bin/bash
# Retries `check -p semio-framework-repo-cli` until green (a peer's half edit may break it), then runs the native install, retrying it too.
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; cd "$(git -C "$H" rev-parse --show-toplevel)" || exit 2
L="$H/🗑️generated/install-when-green.log"; : > "$L"
for a in $(seq 1 60); do
  "$H/rr.sh" cargo --language=en --store=shared --configuration=prototype -- check -p semio-framework-repo-cli > "$H/🗑️generated/repo-cli-check.log" 2>&1; c=$?
  echo "$(date +%T) check $a exit $c $(grep -m1 '^error' "$H/🗑️generated/repo-cli-check.log" | cut -c1-160)" >> "$L"
  [ $c -eq 0 ] && break; sleep 60
done
[ $c -eq 0 ] || exit 1
for a in $(seq 1 6); do
  "$H/rr.sh" run repo-mcp:install --language=en > "$H/🗑️generated/install-backlog.log" 2>&1; c=$?
  echo "$(date +%T) install $a exit $c" >> "$L"; [ $c -eq 0 ] && exit 0; sleep 60
done
exit 1
