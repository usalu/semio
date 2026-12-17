# Host fixture alignment

Removed the retired attachedImages field from 15 host-sample test files covering capacity gates, lane and reservation logic, offload, resident and bootstrap. The Host schema is closed; these fields were invalid. The retired leaked-images host gate test had no remaining production sweepImages caller or host gate contract and was removed. Sampling tests remain under the sampling owner's concurrent change; disk-image-ban and doctor fixtures describe different contracts and remain intact.

The first scoped run exposed a stale lane-charge text assertion: the live decision now feeds the admitted host, derived from the sampled host, to the charge view. Updated the assertion to verify both transformations without changing the actual decision. Repo light run 20261216T224301863Z-93712-m54qwp passed 25 tests and 69 assertions across elastic gate, lane-charge and independent hold-and-wait oracle tests. No Cargo build or native maintenance ran.

## Files updated

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎚️elastic-reservation/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🏧️lane-charge/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📉️elastic-curve/🚪️gate/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📉️elastic-curve/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📐️elastic-largest-fit/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪟️lane-scale/zz.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪪️queued-since/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/zz-dbg.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/zz-de.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🧮️farm-width/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/👻️requester-gone/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts`

## File removed

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💿️leaked-images/🟦️.ts`
