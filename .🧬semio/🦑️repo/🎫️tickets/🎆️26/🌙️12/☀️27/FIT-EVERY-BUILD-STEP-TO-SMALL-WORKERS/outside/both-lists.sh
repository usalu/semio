#!/bin/zsh
# 🎚️ The two tests of waiting outside under the strict lock, first with the empty list, then with the filled one: outside/both-lists.sh, from the checkout root
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; M=~/.local/share/semio/bounded-mirrors/turn-9; P='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside'; D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🚶️outside/🧪️tests/🟦️.ts'
for l in policy.json policy-filled.json; do echo "######## $l"; cp "$T/outside/$l" "$M/$P/🔣️.json"; "$T/outside/under-the-lock.sh" "$P/🧪️tests/🟦️.ts" "$D"; done; cp "$T/outside/policy.json" "$M/$P/🔣️.json"
