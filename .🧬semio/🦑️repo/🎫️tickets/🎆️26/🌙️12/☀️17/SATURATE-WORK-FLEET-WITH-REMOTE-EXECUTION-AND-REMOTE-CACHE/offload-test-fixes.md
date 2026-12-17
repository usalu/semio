# Offload Test Fixes

## Gate suite (`🧪️tests/🚪️gate/🟦️.ts`)

Result: `bun test ./<gate file>` now passes 8 of 8 (was 7 of 8).

### 1. Strict-mode ajv failure in the broker preview test

- Failure: `required property "growthRequired" is not defined at AdmissionV1#/allOf/0/if (strictRequired)`, then the same for `fleetOnly` inside `then.not`.
- Cause: the headroom schema (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`) used bare `required` in the `if` and `not` subschemas. Ajv strict mode requires each required property to be defined in the same subschema.
- Fix (schema, not the test's ajv config): the `if` declares `growthRequired: const true`, and the `then` declares `fleetOnly: false` instead of `not.required`. Both are equivalent to the original, because the top level already pins `growthRequired` and `fleetOnly` to `const true` and `false` respectively when present.

### 2. Overhead EWMA test

- Failure: `expect(readOffloadOverheadV1(root)).toBe(10000)` received `9999.9985`, and later `toBe(15000)` received `14999.9994`.
- Meaning of the value: the stored overhead decays toward the authored floor with a half-life measured by the file age (`readOffloadOverheadV1`, `overheadHalfLifeMilliseconds`). A few milliseconds of file age legitimately lower the value, so exact equality was a flaky assertion, not a defect in the implementation.
- Fix (test): the three decayed reads use `toBeCloseTo(x, 0)`. The first read of the absent file still checks the exact floor.

## Tools provisioning

- Initial `repo tools verify`: bazel 8.4.2 missing, plus node (24.15.0 vs 24.22.3), wasm-bindgen (0.2.126 vs 0.2.129), go, python-oracle, micromamba, cmake, ninja, wasm-opt and tectonic missing or differing (10 of 22 pinned tools).
- `repo tools setup all` was run in the background. It did not finish: it was cancelled by the 1500 s command timeout (exit 124) while still funding the dependency store, so the host remains unprovisioned. Log: `🗑️generated/tools-setup.log` in this ticket folder.
- `repo test-file` on the gate suite still fails: `The pinned test tool bazel is not provisioned on this host ... run repo tools setup all`. Result: 0 passed, 1 failed, 68.3 s. Log: `🗑️generated/test-file.log`.
- Next step: re-run `repo tools setup all` with a longer budget (the dependency store funding takes many minutes on this host).

## Changed files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🚪️gate/🟦️.ts`
