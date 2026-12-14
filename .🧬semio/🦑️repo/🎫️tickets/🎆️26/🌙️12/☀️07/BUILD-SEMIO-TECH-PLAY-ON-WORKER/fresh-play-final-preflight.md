# Fresh Play final-stage preflight

Managed Bun import run `20261213T213959078Z-88221-ueu1rh` failed for both plugin build driver and Puzzle Rust script: `requirePreparedPrototypeComponentV1` is missing from `plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts`. Flow Rust script imported successfully. Earlier registry and scene lane imports passed in run `20261213T213734012Z-86749-r8rrgj`. These are live observations; capture may race concurrent source changes.

Live interaction owner `75463bcd…` defines `dispatch_interaction_action` with four explicit arguments at `plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:370`, and its only call at `plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:137` supplies all four. It differs from the verified 223 pair, but does not exhibit the previously reported arity mismatch. No Rust compilation was run.

## Reapplied linkage repairs

Restored the four previously verified driver caller edits against SHA-256 `377b0c65633a26b7f5fc591fb0a63054a29e7b70bb56f892c3df19d7787930d1`, producing `d70c5d76e90fe1546c8d3fb3a19f77bc03530a7624ba322a723ae61ae37efc89`; reversible diff is `prototype-driver-reapply.patch`. Restored the tested Guest IO native Cargo call against `390e1c7f403b150d87ed877dfb9463b3078f387fb3c8f10e19f1c707deff0d5a`, producing `5063f54fdd20805e9e12768f43a5dbc6d3efd299c02e404a432446576140ecce`; reversible diff is `puzzle-cargo-reapply.patch`.

Real driver and Puzzle script imports passed `20261213T214223322Z-89710-uwyhsd`. Guest IO behavior passed in `20261213T214238448Z-89841-ga6w0i`; that combined driver suite had three failures in existing fixture bindings and a source assertion. The focused component source-generation binding passed 13 assertions in `20261213T214246722Z-89881-o1crx6`. No full build or Guest IO integration run was started.

## Driver test harness

The lock settlement test now calls the actual `componentSnapshotLockScopeV1`, the prototype gate includes the actual extracted `snapshotStepOwnerV1`, and the source assertion checks the current original workspace plus issued source root. The full focused driver suite passed all 17 tests and 190 assertions in `20261213T214415219Z-90849-7qvkkz`. No production code was changed for the harness repair.
