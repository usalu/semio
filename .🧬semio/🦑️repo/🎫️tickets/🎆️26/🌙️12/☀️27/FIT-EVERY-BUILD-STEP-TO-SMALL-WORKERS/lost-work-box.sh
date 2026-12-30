#!/bin/zsh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
# 📦️ The two banned cache-gc test files, only inside the sandbox of trial-59-41 (writes only in its box): first with the text of lost-work-never-expires-stage, then with live's text, one after the other. Start through hub-slot.py.
T=${0:A:h}; W=$HOME/.local/share/semio/trial-59-41; BUN=$(/bin/ls -d /Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a*/bun); L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
live=$(mktemp -d "$T/🗑️generated/live-text.XXXXXX"); mkdir -p "$live/tree"
for pair in "loststage:$HOME/.local/share/semio/lost-work-never-expires-stage" "lostlive:$live"; do name=${pair%%:*}; stage=${pair#*:}
 mkdir -p "$W/$name"; python3 -I "$T/trial-59-41/trial-mirror.py" "$stage" "$W/$name/mirror" "$L/🧹️cache-gc/🧪️tests/🟦️.ts" "$L/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts" || exit 8
 TRIAL_BOX=$name TRIAL_LIMIT=1200 "$T/trial-59-41/box.sh" /bin/sh "$T/lost-work-box-inner.sh" "$BUN" > "$T/🗑️generated/box-$name.txt" 2>&1; echo "$name: box exit $?"
 grep -E "^=== | pass$| fail$|^\(fail\)|^exit|TIME LIMIT|still running" "$T/🗑️generated/box-$name.txt" | sed 's/🧰️framework.*🏗️build//' | cut -c1-240
done
rm -rf "$live"
