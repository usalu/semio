# Owner-bound native policy producer layer

The producer-only patch is `🗑️generated/native-policy-owner-producer-on-nq.patch`, SHA-256 `1b156316b634f604ffc13380d1b343d8d31a538917ee7e17ac2653f6e30aae3d`. Its exact per-path base hashes and whether each base comes from `nq/tree` or live are in `🗑️generated/native-policy-owner-producer-on-nq-base.json`. Compose it **after** the exact existing `nq` stage/combined patch; it is not a patch against all-live source. Recheck all preimages at composition time. The existing `nq` stage and live source were not edited.

Changed paths, relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules` unless otherwise noted:

- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📐️observation/🦀️.rs`
- `📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs`
- `📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers/🦀️.rs`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️.rs`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🔬️self-check/🦀️.rs`
- The three corresponding Cargo manifests for the readiness crate, fleet-command crate and fleet-status worker-reader crate.
- Root `Cargo.lock`.

Each of the four hashes is taken from the same raw `include_str!` constant fed to its owning reader parser; it includes whitespace and final newline. The summary owner becomes fallible at qualification (`Value::Null` on invalid JSON) and checks the same worker numeric policy before returning its hash. The existing worker observation, fleet and roster numeric checks remain. The aggregate refuses differing worker-owner hashes. After all validators pass, the existing scratch daemon check must also pass before the producer emits `nativeReadinessPolicy: {version:1,policies:{roster,workerObservation,workerFleet,workerSummary}}`; if policy evidence is absent despite an otherwise successful report, it changes the report to failure. The existing native source `digest` is untouched; the producer does not manufacture binary, cut or expected policy claims.

Three direct `semio-framework-hash = { workspace = true }` edges are added, with matching sorted lock entries. The existing hash interface is `semio_framework_hash::sha256_hex(&[u8]) -> String`; its crate has no normal or build dependencies, so adding each edge cannot create a path-dependency cycle through that crate. The existing reader facade already depends on the worker-summary crate and the fleet command already depends on that facade, so exposing the worker owner adds no new edge. The aggregate’s exported type is a repository-owned Rust struct rather than a third-party JSON type. This is a source-level graph check, not Cargo resolution.

The patch contains Rust unit test inputs for each owner’s actual parser bytes, all-owner agreement and refusal, success/failure wire behavior and preserved digest. No Rust tests or compiler ran. The final patch was regenerated after a 10-preimage, full-hunk in-memory check, run `20261227T112158843Z-34721-phsp04`; three manifest/lock hash edges and dependency-free hash crate were independently checked in `20261227T112115609Z-31314-p7gprj` before the final aggregate type-only refinement. The Node/Ajv schema oracle accepted/rejected six structured owner-wire fixture cases, run `20261227T112047130Z-28983-azviq3`; the broader scanner/model passed 15 cases in `20261227T111413915Z-96355-30dr2r`. Those models do not execute the Rust patch.

This layer intentionally does not modify the Rust supervisor, JS bootstrap, overall SelfCheck schema or warm gate. Those current `nq` consumers expect the older numeric field and will reject or mis-handle this structured producer until coordinated consumer/schema layers are composed and tested. Independent trusted expected values, binary/source-cut binding and gate-cache invalidation are still required; an owner hash is self-reported evidence, not proof by itself. A managed full native build and actual real-reader/wire tests are required before qualification or use.
