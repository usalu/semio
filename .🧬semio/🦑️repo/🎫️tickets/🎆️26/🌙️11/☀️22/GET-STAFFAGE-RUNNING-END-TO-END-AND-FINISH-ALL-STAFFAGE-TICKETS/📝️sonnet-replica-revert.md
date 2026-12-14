# Replica set-back of local edits (g1-m03): root cause, mitigation, code fix

## Root cause (proven)
The daemon on g1-m03 ran in the receive-only "rebaseline" mode since 2026-12-13 10:32 (`.cache/f/boot/rebaseline.json`, `by: lift`, written when g1-server lifted the retirement of g1-m03 with hlc 1797154358160). `content-compare.json` was `done` at 10:45, but the marker was never lifted, because:

1. The marker is lifted only inside `Replica::publish_all` (after `report.retry` is all unappliable and the queue is empty). The Rust daemon loop never calls `publish_all` (only `publish_paths` / `publish_new_paths`; `publish_all` is used by seed/join and tests). So in the daemon the marker is permanent.
2. While the marker exists:
   - `publish_paths` holds every publish while the replica is not caught up (nothing publishes: no journal entry for edits), and as soon as it is caught up, any changed file that differs from the mesh head gets verdict `restore` (`rebaseline_verdict`): the local bytes go to `lost/`, the head is re-applied.
   - `follow::put` forces `older = true` when `receive_only`, so any inbound/queued event overwrites a differing local file (bytes to `lost/<hlc>/`).
   - `reapply_kept_rows` and `compare_step` re-queue every file that differs from the head.
   New files publish (first put), edits to existing files revert: matches the evidence. Whether an edit survives depends on timing (whether a caught-up publish turn or a queued event hits it first): black-alder (16 MB) survived, sunbather/fig-tree did not.
3. Evidence: my probe (newline appended to `humans/hiker-with-trekking-poles/🔣️.json`) was reverted after 45 s; `.cache/f/lost/1796958569942-000117-g1-server/<path>` holds my edited bytes (860329 B). Not the git stage/index realm: those paths are `.git/index` only and are skipped (`index_realm`).

## Mitigation applied (live, 18:13)
Exactly what `rebaseline_lift` does, by hand: wrote `.cache/f/boot/resynced.json` `{"version":1,"hlc":"1797154358160-000000-g1-server"}` (so the lift resync does not re-arm) and removed `.cache/f/boot/rebaseline.json`. Backups in `🗑️generated/replica/` (rebaseline.json.bak, content-compare.json.bak). No daemon restart needed.

## Proof
- 18:13:34 appended a newline to humans `hiker-with-trekking-poles` and vegetation `atlas-cedar`: both published to the store within 20 s (segment 000000000123 of g1-m03, hlc 1797182033788 / 1797182033904, base = HEAD sha) and stayed on disk for 9+ min (watch.out, 110 samples, size unchanged, marker not re-created).
- Probe files restored byte-exact afterwards from the saved copies (restore publishes as a normal edit).

## Code fix (source; not rolled out)
In `🔁️replica/⚙️engine/🦀️.rs` and `🛬️follow/🦀️.rs`:
- `publish_paths` lifts the rebaseline marker itself once compare is done, the head was compared, the queue is empty and the replica is caught up (so the daemon loop ends the restart; before any file is judged).
- New `Replica::edited_after_rebaseline(target)`: file mtime >= marker `atMs` is an edit on top of the restart, not the stale tree. Used by `follow::put` (`receive_only` no longer forces `older`), `compare_step` and `reapply_kept_rows` (do not re-queue such a file).
- Test (TDD) `the_incremental_publish_of_the_daemon_lifts_the_receive_only_marker_and_an_edit_after_it_is_published_not_set_back` in `⚙️engine/🧪️tests/🦀️.rs`.
Status: the test could not be run yet. `repo test-rust` via MCP fails on this machine ("Cargo runs only through the native repo binary"; live build tool also fails to load a half-written boundary module). A direct `native/repo cargo` run was started (output `🗑️generated/replica/test.out`) and was still fetching crates (cold lane). The daemon binary rollout needs the updater build (`native/build.log` currently fails: Cargo.lock of the pinned source behind its manifests), so the fix is not live; the manual lift above holds until a new rebaseline marker is written (a future retirement lift or register-lag guard). If it recurs: repeat the two-file lift.

## Other findings
- Coordinator's 10:47 wave of old content and the stripped `.feature` files are consistent with this mode (restore verdict reverting to mesh head after compare, plus follow overwrites); those paths were reverted to the head content of the mesh, which equals HEAD for files not changed since.
- Open: 740 blob-missing paths from g1-server and g1-m07 publish-held do not block publishing now (they are `stuck`, unappliable).

## Follow-up (19:20)
### New blocker: g1-m03 was retired again at 18:26
`origins/g1-m03/retired.json`: `retired: true`, by g1-server, hlc 1797182782155 (18:26), reason "stale-base-write: old publisher code ... (lane SW); paused until it runs the stale-base guard (publish level 2). Undo: bun sw-retire.ts g1-m03 undo". The attestation of this daemon now says `publishCode: 3` (the fleet floor), so the stated condition is met, but I did not run the undo myself: a retirement is a server-side safety control owned by lane SW. While it stands, `own_retired()` makes the replica receive-only again (edits are not published, and follow sets differing files back, because the `older` shortcut still applies to retired origins; my `edited_after_rebaseline` guard only covers the marker case). Needs a decision by the dev/SW lane: run the undo. After the undo the daemon writes a fresh rebaseline marker by itself (`lift_resync`); `🗑️generated/replica/guard.sh` (running, polls every 60 s) lifts it again (copies the marker, writes resynced.json with its hlc, removes it) until the fixed daemon is installed.

### Other machines (store `origins/*/retired.json`, `attest.json`)
- Un-retired and `sync: false`: g1-m01 (lifted 15:58 UTC+1 hlc 1797176339), g1-m12 (hlc 1797173970); both attest code 9213f4... (the same daemon as here) or newer, so they very likely sit in the same permanent receive-only rebaseline (the lift marker is written at the lift and the Rust daemon never clears it). g1-m07 was lifted long ago on old code (5b809c...) and is publish-held.
- Still retired (receive-only by design, also set back local edits): m02 m04 m05 m06 m08 m10 m11 m13 m14 m15 m16 m17 m18 m19. Their attestations with `sync: false` and queue ~0 (m06, m08, m12, m14, m15, m17) are consistent with that.
- How they get the fix: either the new daemon binary (digest changes with the three source files, the updater fetches it from the store when a machine offers it, or builds it), or by hand on each machine: write `.cache/f/boot/resynced.json` `{"version":1,"hlc":"<hlc of the marker>"}` and delete `.cache/f/boot/rebaseline.json` (the marker is local, ignored by the replica; no restart). Not possible from here for remote machines (no write access to their worktrees).

### Build/rollout status
- `repo test-rust` via MCP: fails on this host with "Cargo runs only through the native repo binary". A direct run `native/repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-engine --test scenarios -- the_incremental_publish a_receive_only_restart_holds` is queued in the capacity ledger (host memory shared with ~8 other cargo runs); output in `🗑️generated/replica/test.out`.
- Updater build of the daemon fails: the pinned copy (`fleet/entry/native/source`) keeps the workspace `Cargo.toml` with 917 members but lacks the manifests of 71 test-fixture members (`*/🧪️tests/*companion*/📦️packages/🦀️rust`, e.g. host-capacity growth-companion), so `Cargo.lock` cannot be refreshed. Root cause is the pinned-source selection (native watched files exclude the fixture crates) combined with root members that name them. Fix direction: have the pin also copy every workspace member manifest, or prune members absent from the pinned copy before the lock refresh. Not changed yet (shared infrastructure, other lanes).
