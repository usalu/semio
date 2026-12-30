#!/bin/sh
# 🚦️ One small Cargo check for one opened worker: passes the hub's gate first, says READY, and sends the job only when the go file appears (25 minutes at most). Usage: sh trial-cargo-ready.sh <g1-mNN>
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; G="$D/lifting-2026-12-29/cargo-$1.go"; J="$D/lifting-2026-12-29/cargo-$1-job.log"; rm -f "$G"; : > "$J"
while [ "$(sysctl -n vm.swapusage | sed 's/.*used = \([0-9]*\).*/\1/')" -gt 9000 ]; do sleep 30; done; echo "$(date +%T) swap below 9 GB, asks the gate"
WORKER_ONLY_GO="$G" WORKER_ONLY_TRY_CARGO=1 WORKER_ONLY_BUDGET_SECONDS=600 WORKER_ONLY_TRIAL=1 WORKER_ONLY_SHOW=1 WORKER_ONLY_ORIGIN=$1 WORKER_ONLY_MINUTES=1 WORKER_ONLY_QUEUE_SECONDS=240 sh "$D/worker-only.sh" cargo live "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛤️lanes/📦️packages/🦀️rust/Cargo.toml" >> "$J" 2>&1
r=$?; echo "$(date +%T) cargo job exit $r"; exit $r
