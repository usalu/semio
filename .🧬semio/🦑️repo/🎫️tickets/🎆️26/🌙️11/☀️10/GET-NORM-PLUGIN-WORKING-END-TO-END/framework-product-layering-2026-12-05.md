# Framework must not depend on a product: host-capacity sampling (2026-12-05)

## Finding

`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts` imported the repo product's `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` only to build a default `HostCapacityPolicyV1` for `createHostAvailableBytesV1` (and thereby the module-level `hostAvailableBytesV1`). The reducer `reduceHostSampleV1` reads exactly two parts of that policy: `pressure.*` (six thresholds) and `memory.compressedReclaimBasisPoints`. The router bundle (`🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/📜️script.ts`) reached sampling through `hostAvailableBytesV1`, so the product JSON entered the generic bundle.

## Fix (schema-first, no product import)

- Host-capacity schema `🧬️schema/🔣️.json`: new definition `SamplingPolicy` (EN/DE description) whose `const` owns the sampling defaults (`pressure`, `memory.compressedReclaimBasisPoints`).
- `📡️sampling/🟦️.ts`: dropped the product import and the now unused `readHostCapacityPolicyV1` import; new exported type `HostSamplingPolicyV1` (the narrow slice; every full `HostCapacityPolicyV1` satisfies it); `reduceHostSampleV1` and `HostAvailablePortsV1.policy` take it; the default is the frozen schema constant. A product still injects its own policy through the existing `policy` port.
- Drift guard (test-driven): `🧪️tests/🧷️shipped-policy/🟦️.ts` gets a test that the product's shipped `hostCapacity.pressure` and `memory.compressedReclaimBasisPoints` equal the framework `SamplingPolicy` constant. The product policy stays authoritative for the full `Policy` (Rust, schedulers and tests read it unchanged), so no consumer needed to change.

## Verification (plain pinned bun, `repo tools exec --light bun -- test ./<file>`; note the `./` prefix is required)

- esbuild metafile of the generic router bundle: 358 inputs, zero edges into product roots (scratch `reach.ts`).
- `🔋️available` 17 pass; `🧷️shipped-policy` 2 pass (incl. new parity test); `📡️sampling` 14 pass.
- Behavioural parity (scratch `parity.ts`): `createHostAvailableBytesV1` darwin reading with default vs injected product policy, pressure levels 1/2/4/unknown x 3 host sizes: 0 differences.
- `repo --help` works.
- router-ownership: the product-refusal build and metafile assertions pass (4 of 5 tests); the 5th test spawns the bundle with the plain env, which under bare `bun test` has no `SEMIO_SCRIPT_PROCESS_INVOCATION`, so the router stops with "Original parent Script process invocation required" (a harness precondition, unrelated to layering). `repo test-file` (which supplies the envelope) was queued behind the machine-capacity gate and had not started when this was written; the full 5/5 run is therefore still unverified.
- Not caused by this change: `🏡️resident/🧪️tests/🌡️pressure`, `🕸️graph/🧪️tests/🙋️fleet-read/🍏️macos-reading` and `🪪️graph-state/🙋️wanted/🧪️tests/🍏️idle-grant` fail some darwin rows because they read the live `sysctl` pressure level of this congested host (no `pressure` port injected); the policy parity above shows the framework change is output-neutral.

## Other framework to product imports (not fixed; need design, not a same-way move)

Static imports from non-test `🧰️framework/🔨️modules` into `🛍️products`:

| File | Reaches into the product for | Reachable from the router bundle |
|---|---|---|
| `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts` | `buildPolicy.hostCapacity` (full policy), `createRealDiskWatermarkV1` | no (separate warden process entry) |
| `🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | `buildPolicy.hostCapacity`, `unitCacheChainEnvironmentV1` | no |
| `.../🎟️admission/🏗️artifact/🟦️.ts` | cargo overhead sampler, unit-wait publisher | no |
| `.../🎟️admission/🌱️growth-port/🟦️.ts` | dynamic import of product host-capacity | no |
| `.../🧩️component-pass/🟦️.ts`, `🔁️job-attempts/🟦️.ts` | unit-wait publisher, unit-cache lane, format stamps, cargo profile policy | no |

These need the FULL product policy or product behaviour (cargo unit cache, disk watermark), not a defaults slice. The clean fix is to move each composition root (warden entry, native-build admission wiring) into the product host-capacity area, or to inject the policy and ports from the product; the warden `Sources`/`Entry` schema and its code digest list product files explicitly, so that move must update the schema and the seal tests together. Many more references (Cargo path dependencies, `project.json` schema `$ref`s, tests) also point at the product tree; they are build metadata and tests, not runtime imports of the generic router.

## Follow-up: locale-law-ownership and fixture-law-ownership

### locale-law-ownership (`🧱️locale-law-ownership`)
- Offender: the Kernel vitest config now includes `🎠️kernel/🧩️package-components/🧪️tests/🟦️.ts`, which imported the product schema `🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json` to take the descriptor `components` member for its Ajv/subset-validator shape check (the module doc also linked it). Found by replaying the test's own dependency walk (scratch `walk.ts`): that was the only product edge.
- Fix (schema-first): the kernel's own `🧩️package-components/🧬️schema/🔣️.json` now owns `definitions.components` (the same shape). The kernel test validates against it (Ajv and `validateJsonSchemaSubset`); the doc link to the product was removed. Product side: new test "kernel package components" in `🛂️descriptor-verification/🧪️tests/🟦️.ts` asserts the product descriptor's `components` member equals the kernel shape (descriptions aside), so the two cannot drift. It passes.
- Second, non-layering defect in the same test: `generalInputDirectories` in `🧫️fixtures/🧱️locale-law-ownership/🔣️.json` listed `🎠️kernel/🧫️fixtures`, a directory that no longer exists (ENOENT at the input copy); removed the entry. The layering assertion (line 41) now passes; the rest of the test needs the Vitest policy that only `repo test-file` provides (bare bun: "Explicit Vitest policy required").

### fixture-law-ownership (`🧱️fixture-law-ownership`)
- No layering problem: its first test (general owner runs with all product directories absent) passes.
- Its second test failed on a stale byte pin: `🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json` was legitimately changed in a committed edit (2026-11-22) after the pin. Refreshed that one sha256 in `🧫️fixtures/🧱️fixture-law-ownership/🔣️.json`. Now 2 pass.

### Status of the `repo test-file` confirmations (capacity-starved host)
- router-ownership via `repo test-file` (one job): the first attempt was cancelled by my own 550 s timeout; the second got no capacity grant after 900 s and ended "INCOMPLETE, retry later" (no test ran, not a failure). 5/5 is therefore still unconfirmed; under bare bun 4/5 pass and the 5th needs the script-process envelope.
- locale-law-ownership via `repo test-file`: queued for capacity when this was written. Verified without it: the product-root check (line 41) and the dependency copy now pass, the descriptor parity test passes; the final Vitest run of the Kernel suite (75 tests expected, `generalTestCount`) is unconfirmed, and the count may need adjusting because the kernel config gained include entries.

### Final attempt
- `repo test-file` of locale-law-ownership ran (after 737 s of capacity wait): 1 pass, 1 fail "Explicit Vitest policy required"; test-file does not provide the Vitest policy. The test belongs to the target `@semio-tech/repo-lib:test-locale-law-ownership` (`repo run`); that run waited over 5 minutes for capacity ("session already holds its share"; host at pressure warn, 10 GB swap) and was cancelled by me. So the final Kernel-suite step (75 tests) stays unconfirmed; rerun `repo run @semio-tech/repo-lib:test-locale-law-ownership` on a quiet host.
