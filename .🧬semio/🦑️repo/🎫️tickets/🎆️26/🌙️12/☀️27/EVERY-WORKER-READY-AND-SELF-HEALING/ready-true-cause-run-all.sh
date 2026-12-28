#!/bin/sh
# One queued run of the composition over live: check-b7-2-rebased, image-need, ready-true-cause, ready-tests-repair.
export SEMIO_REPO_SELF_REINSTALL=off
cd /Users/ueli/Documents/semio || exit 2
exec nice -n 15 repo stage test "/Users/ueli/.local/share/semio/ready-true-cause-test-stage" --language en -- \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🥵️host-starved/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🔬️stage-cause/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🔬️stage-cause/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧹️containment/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧪️tests/loop.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️degraded/🧪️tests/🔬️probe.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/✋️held-stages/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/⏱️timing-cause/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🔄️refresh/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/💽️disk-recovery/image-need-stage.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🔂️stage-attempts/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧷️failure-log/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🥇️kept-failure/🧪️tests/🟦️.test.ts"
