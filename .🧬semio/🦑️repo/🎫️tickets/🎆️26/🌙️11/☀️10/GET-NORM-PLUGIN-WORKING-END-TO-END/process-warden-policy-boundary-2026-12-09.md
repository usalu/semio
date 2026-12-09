# Process Warden Policy Boundary (2026-12-09)

The process warden's module-scope imports pull two product-owned JSON files into the base process bundle. The door policy generates an exact regular expression for the operations and aliases classified light; `unadmittedWardenRootsV1` uses it to exempt only those door processes. The product build policy supplies `hostCapacity.memory.floorBasisPoints` (currently 2000) to `HOST_WARDEN_POLICY_V1`; the pressure function uses it as the threshold coupled to the admission gate.

The warden worker entry already reads the real host policy and the loop accepts `hostPolicy` and an optional warden policy, so a proper interface can inject both the capacity floor and the door predicate/pattern into the loop and classifier. However, the current shared default is also read by the process gate, default-parameter functions, separate consumers and tests; migrating just the worker would leave inconsistent or absent defaults. The door predicate also needs an explicit classification input. The product-owned build policy is consumed in both languages and many locations, so moving its whole owner is not a small local change.

A copied neutral projection would only be a safe single-source design if the repository's normal preparation and clean environments regenerate and verify it before any process bundle is built. No existing projection lifecycle was established in this audit. Hardcoding the current number or broadening the door exemption would alter safety or permit drift; neither was done. No source was edited and no test was claimed.

## Implemented transition

The process module now exports only its schema-owned base policy. `hostWardenMemoryPolicyV1` derives the memory-safety floor from the validated host policy supplied to the worker. The repo door boundary owns the exact light-operation and alias pattern; worker startup supplies it explicitly to the loop and classifier. Both inputs are required, and the worker digest includes the repo-owned pattern producer and its policy. The temporary dual path used during transition was removed. A typed fixture supplies the same authored inputs to existing tests.

Focused Bun checks passed: 22 tests / 754 assertions for the independent memory law, shared floor, door fixture, grant lifetime, and loop pacing; a further 27 tests / 135 assertions for incident replay, memory victim safety and backpressure; and the Vitest launcher esbuild ownership assertion (1 test / 19 assertions). The mounted disk-watermark loop and mounted unadmitted detection also passed. The larger three-file product run passed 47 tests and failed two unrelated admission expectations. The same two failures reproduce on pre-edit retained cut `ef4fe7ad1ef1`; build policy, admission implementation, decision and gate were byte-identical, and the admission test was identical after removing the door fixture injection. The older `48e974305b8e` cut differs in those files and passes both, so it does not establish this baseline.

## Final entry points and validation

Production files changed:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`: neutral base policy, explicit memory-policy binding, and injected light-door patterns.
- The sibling `🌊️pressure/🟦️.ts`, `🪓️memory-safety/🟦️.ts`, `🔁️loop/🟦️.ts`, and `⌨️main/🟦️.ts`: typed safety input, required loop inputs, and worker wiring.
- The sibling `🧬️schema/🔣️.json`: include the repo-owned pattern producer in the restart digest.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts`: derive the existing exact pattern from the authoritative door policy.

The typed test policy and migrated tests live under the warden test tree, with integration callers in the product admission, resident standing-claim, and disk-watermark tests. The two pre-existing admission mismatches were stale expectations: the authored 2048 MB light lane grants the 1024 MB minimum of a 2048 MB command even under low free memory. The updated assertion also verifies that a 2048 MB minimum waits, and the mounted command check verifies the 1024 MB grant alongside the 2048 MB planned estimate. The independent Python light-lane oracle remains unchanged.

Combined check: `repo tools exec --light bun -- test` with the seven explicit test paths for warden door-capture, shared-floor, memory-safety, pace, product admission, light-lane, and disk-watermark: 65 passed, 1,657 assertions. The exact process bundle check used `SEMIO_TEST_ARTIFACT_DIR=<ticket>/🗑️generated repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🏃️process/🧪️testing/🧪️vitest/🧪️tests/🟦️.ts --test-name-pattern "Vitest execution requires owner tool/cache policy"`: 1 passed, 19 assertions, including the esbuild ownership boundary. An additional five-file incident and safety run passed 27 tests / 135 assertions; the warden root policy/door filter passed 2 / 45.

Read-only inspection at 2026-12-09 18:51 UTC: live warden PID 38874 was enforce/calm with a 1.1-second-old state. Its published digest `ca89cc5a3b039002` matched the current source digest. No manual restart or signal was issued.

Exact combined command (artifact directory exported as the absolute ticket `🗑️generated` path):

```sh
repo tools exec --light bun -- test \
  "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚪️door-capture/🟦️.ts" \
  "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧱️shared-floor/🟦️.ts" \
  "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🪓️memory-safety/🟦️.test.ts" \
  "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/⏲️pace/🟦️.test.ts" \
  "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛂️admission/🧪️tests/🟦️.ts" \
  "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛤️light-lane/🟦️.ts" \
  "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts"
```
