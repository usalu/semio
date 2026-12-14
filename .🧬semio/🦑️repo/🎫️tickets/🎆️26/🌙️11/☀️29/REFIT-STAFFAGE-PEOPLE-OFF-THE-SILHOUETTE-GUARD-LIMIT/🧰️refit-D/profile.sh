#!/bin/zsh
# ⏱️ The asset process of the matrix alone, inside the grant of its caller: profile.sh <label> <id> [prof] runs `📊️matrix.ts --asset <id>` (the process the generator starts per asset) into `$GEN/profile/<label>`, with the CPU profile of bun as markdown when `prof` is given, and prints the seconds and the digest of the record `cells/<id>.json`, so two labels can be compared byte for byte.
source "${0:A:h}/env.sh"
o="$GEN/profile/$1"; a="$2"; rm -rf "$o"; mkdir -p "$o/cells"; s=$(date +%s)
(cd "$T" && timeout 5400 "$B" ${3:+--cpu-prof-md} ${3:+--cpu-prof-dir="$o"} 📊️matrix.ts --language en --out "$o" --asset "$a" > "$o/run.log" 2>&1); echo "$1 $a: exit $? in $(( $(date +%s)-s )) s, record $(shasum -a 256 < "$o/cells/$a.json" | cut -c1-16), $(wc -c < "$o/cells/$a.json" | tr -d ' ') bytes"
