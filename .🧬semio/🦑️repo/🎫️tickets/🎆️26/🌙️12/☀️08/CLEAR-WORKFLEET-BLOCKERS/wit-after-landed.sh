#!/bin/zsh
cd /Users/ueli/Documents/semio
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS"; G="$T/🗑️generated/wit"
base=$(/usr/bin/grep -c "FLY83.*LANDED" "$T/coordination.md")
until [ "$(/usr/bin/grep -c 'FLY83.*LANDED' "$T/coordination.md")" -gt "$base" ] && /usr/bin/grep -qE "^rc=|^test result" "$G/test7.txt"; do sleep 20; done
FO="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation"
R="SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests -p semio-plugin-instance-app -p semio-plugin-publication-mounted > "$G/check7.txt" 2>&1; echo rc=$? >> "$G/check7.txt"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-publication-mounted --test provisional-witness > "$G/test8.txt" 2>&1; echo rc=$? >> "$G/test8.txt"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path "$FO/📃️/📦️packages/🦀️rust/Cargo.toml" --test pending-original-page > "$G/test9.txt" 2>&1; echo rc=$? >> "$G/test9.txt"
echo done >> "$G/queue-done.txt"
