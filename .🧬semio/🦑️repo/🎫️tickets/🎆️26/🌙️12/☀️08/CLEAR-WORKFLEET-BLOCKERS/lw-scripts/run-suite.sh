#!/bin/bash
cd /Users/ueli/Documents/semio || exit 2
W="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden"
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door"
G="$(dirname "$0")"
args=()
while IFS= read -r f; do args+=("$W/$f"); done < <(cd "$W" && find 🧪️tests ⏯️resume -name '*.ts' -not -path '*fixtures*' -not -path '*🎛️policy*' | sort)
echo "files: ${#args[@]}"
SEMIO_LANGUAGE=en repo test-file -- "${args[@]}" "$D/🧪️tests/🚦️startup/🟦️.ts" "$D/🧪️tests/🤫️quiet/🟦️.ts" > "$G/warden-suite3.log" 2>&1
echo "exit=$?"
grep -E "^(passed|FAILED)|^test-file:" "$G/warden-suite3.log" | cut -c1-220 | tail -45
