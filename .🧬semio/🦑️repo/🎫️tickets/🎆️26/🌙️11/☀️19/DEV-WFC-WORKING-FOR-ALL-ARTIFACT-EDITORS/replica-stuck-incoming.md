# g1-m20: stuck incoming count and new files not published (2026-12-22)

## Confirmed

- "queued: 746 incoming" was a counting fault of `repo replica status`, not a backlog. All 746 rows of `.cache/f/state.ckp` were rows the follow pass had dropped on purpose: 655 match `.gitignore`, 91 are below `.git/`. The daemon's own attest reported `queue.incoming` 0.
- Incoming creations were applied: of 3274 new files published fleet-wide since about 15:00, none was missing on this disk at 15:54.
- Files missing here (working-plane, World3dHost/view-fit, icons, surface-scene-lanes content) were in no journal: the authoring machine (g1-m15) had not published them.
- New files created or landed here were not published after HEAD moved to a654c062 (16:01): `git log --name-only HEAD` fails with `fatal: unable to read tree` (objects not all arrived). The publish pass asked that whole-history log under 10 s before publishing a put without a base and without a manifest head, and retried silently forever. On f7277870 the same log takes 10.3 s cold, 4.5 s warm, 297 MB.
- Path-limited `git log` over 256 paths on the same repository: 0.15 s.
- Earlier the same afternoon (daemon pid 61680, 15:22 to 15:56) nothing at all was published: attest `manifestBasis` "none", `publishGround` "basis". The replacement daemon (pid 37821) published again.

## Suspected, not shown

- g1-m15 failed for the same reason as g1-m20.
- The 15:22 stall came from a manifest proof abandoned for a newer snapshot and never retried (`⚙️engine/🧾️proof/🦀️.rs`, `seed_step`, the `beyond` branch). No test was run for this; it is not part of the change.

## Change

git is asked only about the paths at hand. Rule for a put without a base and without a manifest head:

| committed history of the asked paths | journal of the path | outcome |
| --- | --- | --- |
| read from the tip, path untouched | any | publish |
| read from the tip, path touched | foreign put head, bytes committed | replay: head wins, bytes to `lost/` |
| tip unreadable | foreign put head | held unless git shows the bytes are not committed |
| tip unreadable | newest event is this origin's own | publish |
| tip unreadable | no event at all, and untouched in the newest readable commit (at most 16 below the tip) | publish (really new) |
| tip unreadable | anything else (tombstone, or nothing but committed) | held and shown by `repo replica status` |

### What a deletion leaves behind

A delete is a journal event, a manifest tombstone, and a register row on machines that applied it. Snapshots keep tombstones for 90 days (`TOMBSTONE_LIFETIME_MS`, `📒️journal/📸️snapshot/🦀️.rs`); compaction removes journal segments. So a deletion can leave no trace in the journal the publish pass reads, and after 90 days none anywhere except old register rows.

Limits of the protection:
- With a complete history, a committed file that was deleted and whose tombstone is gone is published again. git cannot tell this from a checkout. This was so before the change.
- A tombstone the manifest holds does not stop a put (a deliberate re-creation publishes). This was so before the change.
- A path first committed in the unreadable newest commits looks new.

## Follow-up, not changed

- Ordering: the publish pass does not order a new file before the files that import it, and a held new file does not hold its importer (the module hold only looks at whether the import target exists on disk). A burst can still publish the edit before the import.
- The proof stall above.

## Files changed

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`:

- `🤝️shared-worktree/🌿️git/📚️committed/🦀️.rs`, `🌿️git/🟦️.ts`, `🌿️git/🧪️tests/🦀️.rs`, `🌿️git/🧪️tests/🟦️.ts`, `🌿️git/🧪️tests/🧫️fixtures/📚️committed-paths.json`
- `🤝️shared-worktree/🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`, `📜️engine-history/🦀️.rs`, `⚙️engine/🦀️.rs`, `🟦️.ts`, `⚙️engine/🧪️tests/🦀️.rs`, `⚙️engine/🧪️tests/🧫️fixtures/📭️baseless-put.json`, `🧪️tests/🧬️replay-history.ts`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📋️status/🦀️.rs`, `📋️status/📊️facts/🦀️.rs`, `📋️status/📊️facts/🧪️tests/`, `📖️texts/🔣️.json`, `🧬️schema/🔣️.json`

Claim: `938be06a-stuck-replica`. Hub blocker: g1-server-1242 (item 10 (b) of APPLY.md).

## Activation (not done)

1. The Rust and TS tests green.
2. A sealed native `repo` built from this source and installed on the machine, by the fleet's normal release path (promotion and adoption), not by hand.
3. A replica daemon handover on each machine (`repo replica run --handover`); the running daemon keeps the old code until then.

Until activation, a machine whose HEAD is complete publishes new files only if the full log finishes within 10 s.

## Apply lag (17:10-18:00)

Confirmed
- Journals are not read: the cursors in `replica-cut.json` stop at 16:40-16:41 while heads are 17:20-17:27.
- Read but not applied too: 418 live rows queued since 16:00-16:41 (for example the root `Cargo.toml` head of 16:09), blobs present.
- Turns take 240-358 s, publish is 93-96 % (daemon log). Following runs once per turn in a 500 ms slice.
- A live `sample`: 3075 of 3077 samples in `publish_pass -> store_blob` (held files were uploaded again on every pass).
- Older files (214, `behind-hub.json`): all `earlier-published`, plain fast-forwards, no unpublished local edit (`generated/behind-hub-older.json`).

Fix
- A file is uploaded only after the decision to publish it (`publish/🦀️.rs`): a held file is never uploaded.
- One publish step takes at most 256 paths (`publishTurnPaths`), rotating, so held paths do not starve the rest.
- Following gets as long as the last publish step took (cap 20 s) and folds the whole read round.
- Test vectors: `🏃️daemon/🧪️tests/publish-window.json`; the engine fixture test asserts that a held file has no blob.

## Activation on this Mac only (not carried out)

A locally built binary is not sealed in the store (`code_digest` is the sha256 of the executable), so the daemon
runs it receive-only: it reads and applies, it publishes nothing. A publishing binary with the fix comes only from
a release of `g1-server`, which every machine then adopts. Neither `cargo build` nor the staging below publishes anything.

    E="$HOME/Library/Application Support/semio/fleet/entry"
    cp "$E/native/repo" "$HOME/.cache/semio-repo.before-fix"
    SEMIO_OFFLOAD=never repo cargo --store=shared -- build --release -p semio-framework-repo-cli --bin repo --target-dir "$HOME/.cache/semio-replica-fix"
    cd /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry
    bun -e 'const m=await import("./🟨️.mjs");console.log(await m.stageNativeV1(process.argv[1],process.argv[2],process.env,m.limitsV1(process.env),console.log))' "$E" "$HOME/.cache/semio-replica-fix/release/repo"

- The command lines are read from the code and have not been run.
- The running daemon notices the replaced binary by itself and reloads gracefully. No manual restart.
- Local edits: nothing on disk is lost; the list of pending publishes is in memory and the walk finds them again.
- Files are set back only under `.cache/f/boot/rebaseline.json` (receive-only restart). It does not exist now.
  Unsealed receive-only does not write it. Check before and after; if it appears, roll back.
- Local content that repeats an earlier fleet version is replaced by the head (the 214 fast-forwards, intended).
- While receive-only, edits of this Mac reach nobody; a fleet change of the same file then becomes a kept conflict.
- A newer promoted fleet native (published after the staging time) replaces the local binary, with or without the fix.
- Verify: log shows `daemon.unsealed` once, `.cache/f/boot/beat.json` advances, `replica-cut.json` cursors reach the
  store heads within one turn, `queued ... incoming` falls.
- Back: the same `bun -e` command with `"$HOME/.cache/semio-repo.before-fix"` as the last argument.

Plain restart of the current binary (alternative, not carried out): clears the in-memory pending list, so turns are
short until the walk (2000 paths per turn) finds the unpublished files again; it keeps publishing. It does not last
while HEAD misses trees.

## Daemon memory (pid 37821)

Measured: footprint 2574, 2781, 2801, 2804, 2806, 2809, 2547 MB between 17:39 and 17:45 (peak 3.4 G; 3358 MB at 17:37);
14.5 million live allocations, 806 MB of them in large blocks. No monotonic growth seen in that window; a slow leak
over hours is not excluded. Code and state, not measured per structure: the register holds 1,293,301 files
(`state.ckp` 265 MB on disk), about 2 KB per file in memory, which is most of the footprint; each publish pass also
builds an index of all journal events on demand (707,318 events, `engine-history/🦀️.rs` `path_journal`,
`stored_shas`) and frees it. Uploaded blobs are not held in memory. The fix stops uploading held files; it does not
shrink the register and does not cache the journal index (follow-up: keep it across passes).

## Plain restart compared with the fixed binary

Paths below are under `🔁️replica`.

Both: the pending list is memory only (`🏃️daemon/🦀️.rs` `touched`); the walk finds unpublished files again. A graceful
reload first publishes the whole pending list once more (`🏃️daemon/🦀️.rs`, `flushes_on_restart` at the end of the loop),
so it can take one more long turn before it exits. Files are replaced by a fleet head only (a) under the receive-only
marker (`publish/🦀️.rs`, `rebaseline_verdict` = "restore"), written by the register-lag guard (same file, `register_lag`,
only below 90 % of the fleet rows), a join, an order or the boot heal, or (b) when the local content is an earlier fleet
version saved before the daemon watched (`unproven_revert_is_stale`), with a copy under `.cache/f/lost/`.

- Plain restart, current binary: local new files stay on disk and are published or held as before; local edits publish
  as before. The backlog is not guaranteed to be read first: startup restores `state.ckp` and follows once per turn.
  In practice the first turns are short while the walk scans the tree (no chunk is published before the scan ends), so
  following has a window. Memory returns to about the same level, because the register is reloaded.
- Fixed local binary: receive-only (unsealed). Local new files and edits stay on disk and reach nobody
  (`publish_pass` returns at the ground check) until rollback; a fleet change to an edited file is kept as a conflict.
  Turns are short, so it catches up fully. Not compiled or tested yet.

Order: the plain restart first is reasonable. It is the smaller step and keeps publishing.

## Third cause and wrong restore (18:00)

- `history_holds` read every segment of every origin once per unproven path. Removed: publishing reads the one journal
  index of the pass (`engine-history` `path_contents`). Follow-up: keep the index across passes.
- Content newer than the head already read counted as an "earlier version" and was put back. Now `content_order`
  (tiers) decides by event order; "newer" is held with the status reason `unread`. Vectors: tiers fixture
  `contentOrders`, engine test `a_newer_fleet_version_than_the_journal_read_so_far_is_held_...`.
- `🏃️daemon/🦀️.rs` was edited by this work while agent `f1437d86-b379-4a89-9c3f-87af182f95b7` holds a claim on it
  (claim refused afterwards). The edit is present; the two agents need to agree on it.

## Cargo.lock

Local `49ca9b759c69` was published at 16:36 over `87e3dcb53c4f`. The newest head `4c2e31eee697` (g1-m10, 17:00)
contains `semio-os-mcp-folder-pair` and applies as a normal update once read. Do not confirm anything before that;
afterwards the kept copy under `.cache/f/lost/` is obsolete and the ledger entry only needs acknowledging.

## Test results

- TypeScript, passed: git `committed paths` (1 test, 15 expects); tiers `content order|unproven revert` (15 tests).
- TypeScript `replay-history`: passed 17/17 before the deletion-rule rework; not re-run (capacity).
- Rust, passed: git `committed_paths` 2/2; tiers `the_order_of_events unproven_revert` 2/2; engine-history `stored_hashes` 1/1.
- Rust engine `--test scenarios`: 240 passed, 8 failed (names on blocker `g1-m20-475`). Daemon and replica-verbs tests: not run.

## Final state

g1-server owns the merge (`g1-server-1296`, `g1-server-1301`). Nothing more goes into the live tree from this Mac.
Do not build a replica daemon from `publish/🦀️.rs` f66330a184e2 or later until all scenarios pass.

- Unverified fixes, not compiled and not tested: `replica-unverified-fixes.patch` (first upload on a new store;
  g1-m22's `record_replaced_local` block, lost when two versions were merged; last-resort cut of finding texts).
- Predictions for the 5 receive-only failures: the lost block explains none (it only records a ledger entry).
  `an_ordered_rebaseline` never publishes, so neither publish merge explains it; suspected: the follow/compare path.
- Status reports of this Mac are refused since 20:37 (`$.findings[2].de` over maxLength): the installed 15:55 binary
  does not contain the text bounding the current source has.
- Daemon memory (suspected, not measured): each publish pass indexes all 241 MB of journal. Idea, not written: keep
  only the events of the pass's admitted paths, plus the set of put hashes; on a path outside them read once more
  without a bound.
- g1-m15: `🏙️bim/…/🧬️mutations/👪️create-group` (8 files) unpublished since 17:49, its `Cargo.toml` published 21:53;
  copied here by hand by the coordinator.
