#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
export SEMIO_REPO_SELF_REINSTALL=off
# 🧪️ Tests of ~/.local/share/semio/overlay-collector-stage (after b7-2-source-stage) in one run; start it through hub-slot.py from the repository root.
# 🔴️ First, once: the red check. overlay-collector-red holds only the orphan test with its new cases over the live sources, so
#    repo stage test "$HOME/.local/share/semio/overlay-collector-red" --language=en -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts'
#    must fail exactly one case, "a base that holds stage, pool or warm overlays or belongs to a checkout that exists" (live removes the empty bases
#    of an existing checkout); the lock file case passes on live (live removes only empty folders). Then run this script.
# ⚠️ Known red without this stage: pressure-adoption.test.ts (4 cases) and leases/physical callers (git grep outside a checkout), see overlay-collector.md.
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
S="$L/🏗️build/📸️snapshot/🧪️tests"
exec repo stage test "$HOME/.local/share/semio/overlay-collector-stage" --language=en -- "$L/🏗️build/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts" "$L/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts" "$L/🏗️build/🧹️cache-gc/🧪️tests/pressure-adoption.test.ts" "$S/🧹️orphans/🟦️.ts" "$S/🏠️host-pressure/🏠️stages.test.ts" "$S/🏠️host-pressure/🟦️.test.ts" "$L/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts" "$L/⚡️caching/💾️storage/🧾️ledger/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🧪️tests/🧭️callers/🟦️.ts"
