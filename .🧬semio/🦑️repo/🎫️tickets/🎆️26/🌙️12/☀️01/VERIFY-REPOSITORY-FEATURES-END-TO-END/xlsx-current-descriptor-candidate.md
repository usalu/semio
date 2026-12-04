# Current XLSX browser descriptor candidate

The published prototype Office browser core has SHA-256 `b7f82b15ca1a496140476b62c1207ca53fea49f4613a72ab55ff271905d5a338`, descriptor `87a202cf8bbed6c10d1849d2dd962e86f18e67ffd9f24fc02709d605ae7ad214` and source tree `034239a3d947efd1fea85c35e6b32b8dadd9a1626f3c80a198f7842c2e29733e`. The actual publication checker currently reports 57 changed and five missing recorded XLSX/ZIP paths, with no required omissions. The existing publication is therefore useful for its old seal only, not current-source acceptance.

The published Darwin prototype descriptor emitter is `.cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin/semio-plugin-describe`. Its retained Cargo receipt reports successful construction. A read-only authored-input hash comparison found 160 changed and one missing of 2,091 distinct workspace paths. This conservative comparison is not a full implementation of the freshness checker, but the changed Rust inputs already rule out direct current-input reuse. No newer candidate was established in this audit.

The narrow existing publisher target is `repo run @semio-tech/os-plugin-describe-rs:build --configuration=prototype --parallel=1 --exclude-dependencies`. The task uses the actual freshness-checked descriptor emitter publisher. Excluding graph tasks does not exclude its Rust dependency closure; its memory demand, actual cache reuse and result remain unmeasured. Use the normal Office component build afterwards, then validate the live current source inventory, descriptor and component receipts and browser transpile binding before invoking the browser gate.

The 4,096 MB waiting request with ID `6aZEJMV_aU3fHFn46NJotg` is labeled `edit-health typescript`, not the descriptor producer. Its PID 19431 resolves to the shared-worktree replica supervisor, and the request records that process start time. It was not modified or cancelled.

## Managed descriptor retry

The direct descriptor owner script refused startup because it requires the original parent Script process invocation. It did not build or publish anything. The supported managed prototype target is running as session 75462 with its own progress log and one build slot.

The managed command tried to capture a source snapshot. It received EBUSY while removing the existing repo-3 lane and explicitly fell back to the live tree. It is now waiting for ordinary host admission under memory pressure. Any emitted descriptor must pass the normal provenance and freshness checks before the Office component can reuse it. Current-source browser acceptance still requires the separate sealed component and publication checks.

The Bun prerequisite and freshness suites passed 22 individual tests in a terminal run. The broader attempt was stopped by the host Warden before the component-receipt suites produced a verdict.
