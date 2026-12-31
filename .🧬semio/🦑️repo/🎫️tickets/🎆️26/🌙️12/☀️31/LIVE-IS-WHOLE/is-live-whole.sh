#!/bin/sh
# 📏️ Every ten minutes one line on is-live-whole.md: how many crates and source files live names and does not have, and whether the hub's list is the good one. Reads only, a few seconds each. Ends when 🗑️generated/is-live-whole-stop exists. Usage, from the checkout root, detached: sh is-live-whole.sh
D="$(cd "$(dirname "$0")" && pwd)"; cd "${D%/.🧬semio/*}" || exit 9; P="$D/is-live-whole.md"
[ -f "$P" ] || printf '# 📏️ Is live whole?\n\nBy reading, every ten minutes: crates that manifests on live name and that are not there; source files that .rs files arrived in the last 12 hours name (#[path], include) and that are not there, code and tests apart; the sum of the hub list (f255b35a is the bad one). 0 / 0 / 0 is whole as far as reading goes; it does not mean that it compiles.\n\n| Time | Crates missing | Code files missing | Test files missing | Hub list |\n|---|---|---|---|---|\n' > "$P"
while [ ! -f "$D/🗑️generated/is-live-whole-stop" ]; do
  a="$(nice -n 19 python3 -I "$D/absent-paths.py" | tail -1 | sed 's/.*, \([0-9]*\) absent/\1/')"; nice -n 19 python3 -I "$D/absent-sources.py" --hours=12 > "$D/🗑️generated/absent-sources-now.txt"
  c="$(grep '^MISSING' "$D/🗑️generated/absent-sources-now.txt" | grep '\.rs *$' | grep -vc '🧪️')"; t="$(grep -c '^MISSING' "$D/🗑️generated/absent-sources-now.txt")"
  echo "| $(date '+%d. %H:%M') | $a | $c | $((t-c)) | $(shasum -a 256 🌎️hub/Cargo.toml | cut -c1-8) |" >> "$P"; sleep 600
done
