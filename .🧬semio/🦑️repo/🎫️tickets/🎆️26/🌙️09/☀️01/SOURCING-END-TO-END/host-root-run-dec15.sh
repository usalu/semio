#!/bin/bash
cd /Users/ueli/Documents/semio
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
O="$T/🗑️generated/host-root-tests-dec15/$1"; mkdir -p "$O"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests"
args=()
for f in 📐️booking/🟦️.ts 🤝️handover/🟦️.ts 🌐️host/🟦️.ts 🔁️lost-start/🟦️.ts 💓️keepalive/🟦️.ts 🛡️consent-service/🟦️.ts 🤝️late-attach/🟦️.ts 🧯️failure/🔁️same-cause/🟦️.ts 🛟️key-keeper/🟦️.ts 🚪️client/🔇️silence/🟦️.ts 🫥️quiet-service/🟦️.ts 🔄️reload/🟦️.ts 🔐️capability-token/🟦️.ts ⏳️load-outlives-idle/🟦️.ts 🧽️plan-answered/🟦️.ts 📌️snapshot-read/🟦️.ts 🔀️supersession-drain/🟦️.ts 🛑️cancel/🟦️.ts 🧭️start-identity/🟦️.ts ⌨️command/🟦️.ts 🌱️boot-phase/🟦️.ts 🩺️status-deadline/🟦️.ts 🪦️abandoned-start/🟦️.ts 🪪️owner-idle/🟦️.ts 🪵️host-log/🟦️.ts 🛟️older-service-fallback/🟦️.ts 🆔️host-identity/🟦️.ts 🚪️client/workspace-root.test.ts; do args+=("$R/$f"); done
repo test-file "${args[@]}" > "$O/all.log" 2>&1; echo "exit=$?" > "$O/exit.txt"
