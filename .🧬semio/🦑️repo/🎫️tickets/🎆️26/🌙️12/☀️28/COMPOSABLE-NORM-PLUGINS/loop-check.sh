# loop-check.sh <first n> <last n> <cargo args…>: repeats repo cargo until it succeeds or a norm package itself fails
N="$(cd "$(dirname "$0")" && pwd)"; a=$1; b=$2; shift 2
for n in $(seq $a $b); do L="$N/🗑️generated/check-live-$n.txt"; sh "$N/check.sh" "$L" "$@"; echo "run $n $(tail -1 "$L")"; LC_ALL=C grep -aE '^error' -A7 "$L" | cut -c1-240 | head -50; grep -qE '^exit 0' "$L" && break; LC_ALL=C grep -aqE 'could not compile `semio-(hub-norm|s-(artifact|plugin)-norm)' "$L" && break; LC_ALL=C grep -aqE '^error\[E' "$L" && break; sleep 45; done
