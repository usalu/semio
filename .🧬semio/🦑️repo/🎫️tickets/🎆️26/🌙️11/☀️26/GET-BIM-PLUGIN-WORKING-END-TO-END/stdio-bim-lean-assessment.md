# Stdio BIM Lean Profile Assessment

The held bim-native-tagged prototype pass selected the sole semio-hub-stdio-bim-component cdylib; the prior run waited 2,706 seconds at the 6,144 MiB estimate and did not link. Prototype lean policy lists the base stdio and BIM components but not this composition. Adding this package makes the pass eligible provided every selected composition is listed; this was a one-component pass.

The authored component profile changes only LTO from thin to off (same optimization, debug, codegen unit and incremental settings). It does not remove composition dependencies or intentionally change the interface. It changes compilation and linked bytes, so normal source-bound compilation, component/descriptor validation, and receipt/provenance checks remain necessary.

The admission schema assigns cold finals 6,144 MiB for thin LTO and 3,072 MiB for non-LTO. History is partitioned by LTO and target. The inspected local ledger has no exact stdio-BIM final; it has eight lean BIM model component cdylib samples, 1,596–3,548 MiB. If those eight samples are available to the estimator, its same-profile median with 1.15 headroom is about 2,586 MiB. Neither that forecast nor the cold value is a measured bound on the stdio-BIM final, and physical admission and runtime guarding remain required.

A supported next experiment is to add the exact composition to the authored prototype lean list, test policy selection including a mixed composition, capture a fresh source-bound build, and run the ordinary single-component path with strict admission and full descriptor/receipt checks. Observe actual peak and behavior; do not lower physical guards or treat an existing thin-LTO artifact as proof. Compilation may still queue, exceed its forecast, or fail acceptance.

Evidence: held 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts and adjacent policy schema; held 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts and adjacent policy schema; 🗑️generated/bim-stdio-descriptor-local.log; held .cache/b/r/m/components/build-telemetry/units.jsonl.

## Implementation and verification

Added the exact stdio-BIM composition only to the prototype lean list. Neutral vectors cover that package alone, mixed with another listed package, mixed with an unlisted package, and release. The independent SQLite composition oracle failed before the policy change (expected off, received thin). Afterward the supported `repo tools exec --light bun -- test` focused route passed both the derived-policy and SQLite oracle tests: 2 passed, 17 filtered, 423 assertions, exit 0. Admission logic and memory guards were not edited; no compilation was started.

SHA-256 at verification, relative to the Cargo profile owner:

- `🧬️schema/🔣️.json 88716153f10b1495bac95ec270a3598c53d1004e1f89a803a0111e29258ba025`
- `🧪️tests/🔣️.json fbe177527717a7f1acc4dae6c4f7d38131c853753ec9ea87056ac732b6828140`
- `🧪️tests/🟦️.ts befc26056ab9de70b861293af34fcfb12424e310b4d0bf95c0a25fe35de8aef2`
