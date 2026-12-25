# 🧫️ Seal: stale tests (2026-12-24)

No cargo, no build, no type check. Rust laws were read, not run. Patch (ccx before → after): `seal-stale-fixtures-1224.patch`; before-copies in `/private/tmp/claude-501/s/400772887548/scratchpad/fixtures-before/`. Paths below are under `🧰️framework/🛍️products/💻️os`.

| File | Change | Trees |
|---|---|---|
| `🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json` | channel 26 → 27, `descriptorHex` Pack f64 26 → 27, descriptor SHA-256 and catalog generation re-derived | live, ccx |
| `🧪️tests/🧫️fixtures/📇️directory/🌐️browser-document-open-v1.json` | 26 → 27, catalog generation | live, ccx |
| `🧪️tests/🧫️fixtures/📇️directory/🧭️document-open-plan-v1.json` | 26 → 27, `catalogEncoding.expectedHex` and generation | live, ccx |
| `🧪️tests/📨️document-backbone-batches/🟦️.ts` | retention law fills `DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes` (128 MiB) − 1 with four messages of 128 KiB operations (shareable ones, at most 256 KiB, else they stay local and are not retained) | live, ccx |
| `🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🧪️tests/🟦️.ts` | docstring names Vitest | live, ccx |
| `…/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` | lists the operation-settle suite (ccx already did); routing was `plain` (bun), now `vitest` | live |

Kept at 26 on purpose: `commit-witness-capability.json` case "an older channel" (`admitted: false`). The lease corpus' hostile value 14 is also unchanged.

## Results

| Suite | Before (live) | After live | After ccx |
|---|---|---|---|
| `📚️worker-law-suites` (vitest) | 88/16 | 104/0 | 104/0 (scratch clone `cmp/now` with these files) |
| operation-settle | 4/2 under bun | 6/0, `repo test-file` | not run; `repo test-file` in ccx refuses (launcher built for the live checkout) |
| lease contract (bun) | — | 2/0 | 2/0 |
| channel-version parity (bun) | — | 2/0 | 2/0 |
| execution-lease capability | — | 3/0 (`repo test-file`) | not run (bun from its own folder cannot resolve the root-relative schema path) |

No law of these suites is still failing.

## Still open

- `🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json` still says 26. It is that component's describe output with a binary twin (`🛂️.descriptor.semio`), re-derived by a component build, which was out of bounds here. No listed law reads it.
