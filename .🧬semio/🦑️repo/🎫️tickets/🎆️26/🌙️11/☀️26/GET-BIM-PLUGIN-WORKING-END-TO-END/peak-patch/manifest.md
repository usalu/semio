# Peak patch manifest

Not applied. Compare the base sha256 with the live file before copying (drift check). Target root: `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. Do not apply while a cargo test runs (framework scripts execute live).

| patch file | target (relative to root) | base sha256 |
|---|---|---|
| 01-unit-cache-script.ts | ⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts | e73e2160595e4a153c9d66d6a3e86d496c8939d83fd0100ab5ccdc80b1cf372f |
| 02-profile.ts | 🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🟦️.ts | f70185a02ac6e6dc564e194e425c572ec96bf6f8d6806fd3321c1e16b17954c2 |
| 03-profile-oracle.py | 🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🧪️tests/🐍️.py | 581dc9c393799c618a3a7e793232a5ce8ef100a616e3c29df25abaa4f8bc5178 |
| 04-profile-fixture.json | 🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🧪️tests/🔣️.json | e0cb36ca1f9a40c1ff369a2f420a266881775a4c64cacad779b515121125a4ad |
| 05-profile-test.ts | 🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🧪️tests/🟦️.ts | d359cbd028fb1ad0793375b869edd7be0823252e4daeb71f52d4e8b2b8481183 |
| 06-ceiling-test.ts | ⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🏔️ceiling/🟦️.ts (new, no base) | - |

## Changes
1. Fix 1 (01, 06): `unitCeilingKeyV1` (exported) defaults empty crate types to `bin`; `reportUnitCeilingV1` budgets by the key's kind via `unitBudgetMegabytesV1` (library 1536, final 4096), replacing the unconditional `libraryMegabytes` early return. Call sites at :352 unchanged. Enforcement stays `report`.
2. Fix 2 (02-05): `unitProfileIdentityV1` appends `;test=yes` for `--test`, so `unitProfileKeyV1`/`unitPeakKeyV1` differ for lib-test. All readers/writers (script.ts :111, :267, :373, offload 🟦️.ts, admission `readUnitExpenseV1`/`readFamilyPeakV1`, component-pass peak-profile) derive the key through these functions, so no other file changes. Non-test identities are unchanged (existing fixture rows untouched); the test unit re-learns its peak, cache keys untouched.
3. Preflight (`🧠️preflight/🟦️.ts`) reads telemetry/warden rows, not `.peak` files: no change needed.
4. Not run: tests were not executed (no cargo/bun while the build runs).
