# Resident start source audit

Installer run `20261220T111855220Z-39771-0kurtf` on cut `a505a35dd86c` fails source admission because `🚪️client/🩺️status/🦀️.rs` mounts `../🚀️start/🦀️.rs`, which is absent in both the held cut and live tree. The new client root reexports `status::start::try_run` as `run_start`. The exact start file is missing on g1-m08, m10, m13, m14 and m17; g1-m14 carries the same new mount and export, while g1-m17 has an older status/client pair that lacks them. The replica exact-path restore preview returned zero candidates. No authentic source or established complete replacement was identified, so removing the feature or making a stub would be unjustified.

Scoped `repo limits` of the adjacent client directory inspected 18 files and one manifest and reported only this missing module. The relevant paths were reported unclaimed, but no edit was made. No build or second installer was started.


## Actual consumer and ownership

The operation catalogue’s `service` entry lists `resident::run_start` as a native handler and promises detached `service host start` with readiness, progress and cancellation; it is a real generated-dispatch consumer even though no direct Rust call is visible in the tree. The existing TypeScript owner `⌨️command/🌐️host/🟨️.mjs:25` probes consent, connects under startup ownership and verifies service pid, instance, implementation, checkout root, state, tag and endpoint before reporting success. `🏗️composition/🌐️host/🟨️.mjs:116` owns detached issuance: macOS consent and launchd route, Linux cgroup placement, sanitized environment, service-exit records, live ownership and abandoned-start cleanup. The seven neutral startup-custody cases exercise JS `connectHostV1`, including single owner, late release, abandonment, cancellation and restart.

Rust resident transport currently supplies cancellable status and socket/pipe probes, but a bounded search found no matching native detached resident issuance owner or native startup fixture implementing the full route. Those probes alone do not authorize a new child, preserve startup single-flight, perform platform-specific consent/placement, or provide the required custody and cleanup. No implementation, placeholder or dispatch change was made; app compilation remains independent.


## Original-backed service fallback

The native entrypoint runs the catalogued handlers in order and falls through when they return `None`; the remaining native status parser accepts only `service host status` and returns `None` for start. The normal build script route enters the captured kernel, receives the issued Original, creates the matching resource control, and `runUtilityV1` checks that control before forwarding the selected `service` arguments to `runHostServiceCommandV1` and the established TS startup owner. Removed only the unimplemented `resident::run_start` entry from the authored catalogue, regenerated its compact projection, and removed the missing module declaration and dangling reexport. Native status remains registered and startup still uses the first-party owner. The service wrapper now passes `phaseControl.signal` to the host options already accepted by that owner.

The neutral fallback/SQLite and catalogue tests passed 5 tests and 17 assertions (`20261220T113144231Z-77830-1tokwz`), after the new fixture failed before the change. The existing physical startup-custody suite passed all 7 modes and 77 assertions (`20261220T113154297Z-78352-3q1f3f`). Scoped `repo limits` passed the 19-file resident client boundary. The tests verify signal forwarding and cancellation at the connector; no separate native end-to-end startup exit-code test or Rust build was run, and the active service was not touched.
