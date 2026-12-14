# Capacity Growth Preview

Cold compiler units previously spent 60 seconds polling a preview that could never request a supplemental grant. The headroom schema now permits the optional true-only growthNeeded hint. The broker supplies it when the live parent grant and unit prediction make its existing admission growth path eligible. Preview is read-only. The unit-cache wrapper passes that case immediately to actual admission without taking a compile slot; absent hints keep the ordinary wait path.

The wrapper regression failed before the change and passed afterwards. The actual broker test confirms that preview does not book capacity, admission obtains growth, and completion releases it. Focused headroom and cold-class suites passed 6 and 9 tests; existing contention/claim and cache-recheck suites passed 10 and 5 tests. The repository typecheck reported six unrelated diagnostics in importer tests (beyond-host, holder and remote-execution gate), and none in the changed implementation files. No native build was started.

Changed files: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json, 🟦️.ts and 🧪️tests/🧊️cold-class/🟦️.ts; 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts, ⏳️admit/🟦️.ts and 🧪️tests/⌛️headroom-first/🟦️.ts.

## Evidence

- Red wrapper regression: run 20261212T074225337Z-5572-s774ji, snapshot sha256:8dec4641ec70.
- Initial green wrapper and release-test adjustment: run 20261212T074333628Z-6240-7y6okf, snapshot sha256:fd49391652e2.
- Final four focused suites: snapshot sha256:4f6b0e874c8d; headroom-first 6/6, cold-class 9/9, wedge 10/10 and recheck 5/5.
- Typecheck snapshot sha256:fd49391652e2: TS2769 in admission/🧪️tests/🚛️beyond-host/🟦️.ts:25; TS2305, TS2353 and TS7006 in admission/🧪️tests/🪦️holder/🟦️.ts:6 and :28; two TS2769 in build/🌐️remote-execution/🚀️offload/🧪️tests/🚪️gate/🟦️.ts:84. No diagnostic was reported in a changed implementation file. The result covered a snapshot before the final test-only adjustment.

## Exact Changed Source Paths

- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/⏳️admit/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/⌛️headroom-first/🟦️.ts

## Scheduler Protocol Authority

The schema change changed its wire digest, but the selected scheduler manifest still declared the earlier digest; the existing protocol regression reproduced the same mismatch as the Layout run. Updated 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml to declare 5a20797ecfb42382308dcd195252d547ec1e47fdb81d2f3d03a161171514b24c, computed from the current schema. The authority check remains unchanged. Live worktree protocol and scheduler selection tests passed 22/22 in run 20261212T075144233Z-11104-rai51f. The repo test-file snapshot retained the prior manifest and remained red against the stale snapshot, so it was not used to verify this correction.
