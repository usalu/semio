# Fleet silent workers

## Root cause fixed: `stale-entry` on live peers
- The roster entry of a peer was rewritten only after `provisionMilliseconds*10` = 600000 ms, and `reach.entryStaleMilliseconds` is also 600000 ms. Every live peer was therefore `stale-entry` just before each rewrite, and for as long as replication lagged. The cause was also checked before the probe result, so the matrix said `stale-entry` / `sshd-off` / `restart-mesh` for peers whose gate answered. `fleet mesh probe` showed this: `stale-entry` rows with verdict ok (m01, m06, m07, m08, m11, m12, m17).
- Fix, schema first: new policy `reach.entryRefreshMilliseconds` = 120000, used for the entry rewrite and for `entryFresh`. A stale entry whose peer answered a probe within the stale window is now `reachable` (JS and Rust twin). A stale entry with a refused or old probe stays `stale-entry`.
- Files: sidecars/🕸️mesh/🧬️schema/🔣️.json, 🟨️.mjs, 🧭️reach/🟨️.mjs, 🧭️reach/🧪️cause.rs, 🧪️tests/🧫️fixtures/🧭️reach.json (3 new cases), 🧭️reach/🧪️tests/🟦️.ts (refresh cadence test), and a comment in 🚑️healer/🟨️.mjs. `bun test` in the mesh sidecar passes (30 tests). The Rust twin plays the same fixture but I did not run cargo.

## g1-m01 (SIGTERM refused)
- The refusal is `kill(-pgid)` failing with a non-ESRCH error (EPERM on a macOS group with a zombie member). The per-process fallback already follows, so the group failure is noise that lands in the readiness fault. The group attempt in `signalOwnedRowsV1` is now silent (journal kept). The per-process fallback keeps reporting. Files: 🔨️modules/🏃️process/🪓️termination/🟦️.ts, 🚦️guard/🧪️tests/🟦️.ts (new test).
- Action: gate `restart-replica` on g1-m01 (replica was catching up on 13 events): pid 11212 -> 74956.

## g1-m06 (loop-failed)
- The error `schema.definitions.Texts.const[language][code].replace` comes from the OPS1c-20261208 build. The current ready loop already uses `?? code`, so nothing is left to fix in source. The machine only needs to run the current tree.
- Action: gate `restart-replica`: pid 36049 -> 42141. The store now lists g1-m05 and g1-m06 as retired, which only the operator lifts.

## g1-m14 and g1-m17
- g1-m17: the gate answers. Its replica lock was dead, the boot state was stuck at `starting/channel`, and the checkpoint was 5 h old. Gate `restart-replica` brought the replica back: pid 32722 -> 36676. The healer's own order for this (`restart-replica` after 20 min of attest silence, then `direct-restart` through the store) apparently never ran because the matrix and the peer list considered it unmeshed.
- g1-m14: it answers ping but its mesh sshd on port 22977 refuses connections, and its last mesh record is 4.8 h old. The user-level LaunchAgents (replica, mesh service) only run in a logged-in GUI session. After a logout, reboot or FileVault pre-login nothing restarts them, and no gate verb can reach it. The fix is auto-login or a LaunchDaemon, which needs root once. The healer cannot wake it, since `wake` is only for unreachable peers.

## g1-m02 (case-sensitive host filesystem)
- The fault is not raised at partition allocation (that is fold-safe by design). It is raised by the Darwin Rust compiler (`🏗️compiler/🟦️.ts:75-79`), which accepts only the case-sensitive mounted lane (ASIF image, born without root with hdiutil). m02 has the case-folding original `r` partition and a mounted 8 GiB `birth-3db690…` image that never became the lane, so `retireFoldSafeOriginalCompilerV1` never ran. m02 is degraded (native withheld tools and cargo) but works in later stages.
- Not changed: I could not see the lane birth log through the gate. The next step is to find why `birth-3db690…` is not adopted (see `🍎️substrate/🌱️birth`).

## Host name duplicates (m12, m15, m18, m19, m20)
- By design the OS host name is no identity: the advertised name is `semio-<origin>` (`fleetAdvertiseHostV1`) and duplicates never silence a machine. The only fix is `sudo scutil --set LocalHostName`, which needs root and is not a gate verb. Changing the warn finding to info would touch many golden fixtures in fleet-status, so I did not do it. Recommendation: make the finding info and drop the `hostname apply` instruction.

## Evidence after the changes
- The store changed under me: `fleet why-not-ready` now reports most origins as "readiness record expired", g1-m07 and g1-m13 failing in native with `request.kind` / "Original underlying placeholder directory required", and g1-m08 with `replica-catching-up`. These are new faults that I did not investigate.
- The mesh fix only reaches peers once the replicated sidecar closure is adopted and the service restarted.
