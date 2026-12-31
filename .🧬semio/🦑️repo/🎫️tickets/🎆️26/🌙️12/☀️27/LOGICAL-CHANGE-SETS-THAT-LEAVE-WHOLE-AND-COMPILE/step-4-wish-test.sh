#!/bin/sh
# usage: step-4-wish-test.sh ; the test file of the kept wish (`✍️change/📮️request`) and the change command on the joint check-only stage, light line; result in 🗑️generated/step-4-wish-test.log
C="$(cd "$(dirname "$0")" && pwd)"; cd "${C%/.🧬semio/*}" || exit 9; W="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group"
BOUNDED_MEMORY=512 GROUP=1 PARALLEL=2 sh "$C/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh" set-gate-3-steps-3-and-4-CHECK-ONLY-stage "$W/✍️change/📮️request/🧪️tests/🟦️.test.ts" "$W/🧪️tests/✍️change.test.ts" > "$C/🗑️generated/step-4-wish-test.log" 2>&1; echo "EXIT $?" >> "$C/🗑️generated/step-4-wish-test.log"
