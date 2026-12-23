#!/bin/sh
# Waits for the running check of compress, ends the runner before it goes further, repeats the one serving-fix test, runs any hook, then resumes the sequence until 07:30. Run from the checkout root.
T="$1"; OUT="$PWD/$T/🗑️generated/cache-hits/checks"; C="$HOME/.local/share/semio"; H="$C/cache-hits"
until grep -q '"kind": "end", "stage": "compress"' "$OUT/checks.jsonl"; do sleep 3; done
pkill -f 'python3 -I .*cache-hits-check-all.py'; pkill -KILL -f 'repo land check .*check-spoolpin'; sleep 2
nice -n 15 repo stage test "$C/serving-fix-stage" --language=en -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🟦️.ts' > "$OUT/serving-fix-single.log" 2>&1
echo "serving-fix single test exit $?"
[ -f "$H/between.sh" ] && sh "$H/between.sh" "$OUT"
CHECK_UNTIL=07:30 python3 -I "$T/cache-hits-check-all.py" "$OUT" spoolpin="$H/check-spoolpin" landdryrun="$H/stage-landdryrun" grant-program="$C/grant-program-stage" cutoff="$H/stage-cutoff" leases2="$H/check-leases2"
