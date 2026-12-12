# Post-restart sync of g1-m05, 2026-12-11 (restart 13:27 local, 11:27 UTC wall of the boot was 12:27 UTC)

Times are local (UTC+1) unless marked UTC. Read together with `post-crash-convergence-2026-12-11.md`.

## 1. What the 5 to 7 million "vcs" events are

Nothing new and not a cursor reset of this machine. `replica-status.json` (`🏮️status`, `🌊️backlog`) lists, per origin in the store, how many events behind that origin's own attestation is (`estimateEventsBehindV1(attestation.cursors, heads)`), and names the busiest source of the events that origin still has to read (`vcs` = `.git` objects, 66 % share). The rows are the other machines: g1-m13 7.36 M, g1-m17 7.0 M, g1-m04 6.99 M, g1-m19 6.99 M (all offline for days; their attestations are old), the retired origins m02, m10, m16, m18, m15 and others 5 to 6.4 M. The row of this machine is the last one: g1-m05 20,225 events behind. No new protocol or code version is behind the numbers; the 2,000 bound is exceeded by every machine that has been away.

## 2. What really happened at the restart

- The daemon started at 13:30 with `state-rebuilt, reason corrupt: Closed replica state required: checksum`: the payload checksum of the 334 MB `state.ckp` did not match its header after the restart, so the state was thrown away and rebuilt from the store (`state.ckp` is 52 KB since 13:35). The file is overwritten, so the cause cannot be proven; the checkpoint writer syncs the file before the rename but does not sync the directory and keeps no previous generation. A kept `state.ckp.prev` with its log generation is the follow-up that would have avoided the rebuild.
- The consequence is the same state loss as on 2026-12-10 night: 89,000 of 1,076,000 manifest entries known, apply queue 987,093 (535,752 loose objects, 275,561 tree puts, 108,041 links, 60,078 deletes, all without state rows). Everything the replica decides now rests on the "unknown path" rules of the last days (fleet history, mtime against the event, blob published before).
- A torn-file scan of all 6,010 files changed since 2026-12-10 12:00: no all-NUL file.

## 3. Code version

The daemon runs the worktree code (`source worktree`). Its digest after the restart was `fb8255cc` (first seen 08:45 UTC, the tree with my throughput edits on stale module files); the fleet's digest (g1-server, g1-m08, g1-m14) is `5b809c52`. The Windows digest differs from the macOS one by construction (earlier days showed the same), so I compared files: the module `🤝️shared-worktree` held 66 files that differed from the store (62 older than the fleet's, 4 of mine newer and unpublished, based on stale files). Because my edits sat on stale files and would have been published over peers' newer module code, I backed the module up (`C:\t\sync-backup-2026-12-11\module-13h`, 648 files) and installed the store's newest version of every module file (what the replica itself applies, module first). The daemon restarted itself on the changed code (documented self-restart) three times between 14:08 and 14:32, and once more after my later edit; digest now `cfac72ef`/newer. My unpublished edits of this morning (drain rule `cut`, 240 s drain budget, bulk concurrency, identical-republish adoption, applySlice, small immutable copy, `driftEntryV1`) are therefore not in the tree any more; they are preserved in `C:\t\sync-backup-2026-12-11\module-13h` and `C:\t\rpw\mine` and are to be re-landed deliberately on top of the fleet's current files; none had measurably sped up the drain.

## 4. Local work (nothing lost, nothing overwritten)

- Backup of every changed file that was not yet identical to the store at 13:48: 291 files in `C:\t\sync-backup-2026-12-11` (outside the repo, not replicated).
- Of the 6,010 files changed since 2026-12-10 12:00: 5,815 identical to the store, 49 not in the store (build cache, `rustc-gate.exe`, scripts of this ticket), 129 older than the fleet's content (stale copies the apply replaces; their old bytes are in the backup), 17 local edits newer than the store.
- The 55 unpublished edits of the FEM agents seen at 13:48 (FEM ticket folder, matrix-v3, `✏️s/🔌️plugins/🏗️fem/**`, canvas2d input-ledger and layers-session, replica code, ui Tree, plugin command custody) were handed to the daemon with `touch --stdin` (documented) and 38 of them are now identical to the store, i.e. published or equal. 14 are still local-newer and wait for the apply of their queue entries (their publish is fenced behind the inbound entry, `store-ahead`): FEM `slow-probe.mjs`, `app-surface/Cargo.toml`, 3d `Cargo.lock`, ui Tree `state/🟦️.tsx`, renderer `node-tree`, `tree-windows`, `route-and-chrome`, command custody `metadata.rs`, `window-view.rs`, `manifest/🦀️.rs`, admission `🦀️.rs`, `maintenance-ladder`, `typed-command`, `inline-interaction-and-latest-wins`. They are not overwritten: an unknown path whose file is newer than the inbound event is an edit and stays. They are also in the backup.
- The three newer ones at the end of the table are today's edits of this ticket (replica `🟦️.ts`, engine `🦀️.rs`, `🧓️stale-base.ts`: the stale-base fix below).

## 5. Displaced files since the restart (ledger, 12:27 UTC on)

17 ledger records in which this machine lost; `post-restart-displaced-since-boot-2026-12-11.json` has every one with winner, inbound hlc, lost copy, size and what the tree holds now. Twelve are our own events recorded against ourselves (the FEM matrix-v3 scripts, app-surface, command-cost, gesture and play-app files: the content in the tree is the fleet content that equals our newer publication) and are not losses. The real displacements, all by a "structure" decision at 14:02 and 14:04:

| File | Inbound | Our bytes kept in | Verdict |
|---|---|---|---|
| `🖱️ui/🎬️scene/🛤️lanes/🟦️.ts` | g1-server 05:42 UTC, hlc `1796967726718-000014` | `.cache/f/lost/1796967726718-000014-g1-server/…` (11,831 B, with the overlay lanes) | **stale overwrite**, restored |
| `🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json` | g1-server 05:42 UTC | same lost dir (3,533 B, with the `overlayLayers` lane) | **stale overwrite**, restored |
| `🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs` | g1-server 04:12 UTC | its lost dir (16,839 B, with `OverlayLayers`) | **stale overwrite**, restored |
| `🏪️store/⚙️engine/🧳️bundle/🦀️.rs` | g1-server 11:40 UTC | tree equals our content | not displaced |
| `.git/refs/remotes/origin/…wip` | g1-server | private ref | nothing to do |

The 496 displacements between 03:00 and the restart (`post-restart-displaced-2026-12-11.json`, 490 below `✏️s/🔌️plugins`, winners g1-server 284 and g1-m08 210) are the draw plugin and similar files that the fleet had replaced; every one has its lost copy in `.cache/f/lost` and in the store; none is a FEM, canvas2d, ui or replica file.

## 6. The `lanes/🟦️.ts` question: stale inbound or genuine edit?

Stale. The path history in the store: server segment 1410 (05:42:04 to 05:42:08 UTC) is one of the server's republish storms: 4,096 events in 4 seconds, all `put` with `base: null`, among them `lanes/🟦️.ts` with content `2abf8b7e` (10,683 B, without `sceneOverlayLaneText` and without the overlay lanes). The agents' overlay work (11,831 B) is from the evening of 12-10 (the lost copy's mtime is 12-10 15:59). On this machine the sequence was: 14:01:25 the inbound event met our unpublished edit and lost (held back, correct); 14:02:17 the stale-base guard (publish level 2) judged our file "written long before its base" because the base, the server's storm event, carries a fresh hlc, and replaced it with the server's content, our 11,831 bytes going to lost with the winner "structure". The coordinator's hand restore at 14:22 then re-added the export only.

Why the guards let it through: the stale-base rule compares the mtime of the local file with the hlc of the base event and nothing else. A base-less republish of old content has a fresh hlc, so every older file looks "stale". The rings and the history that would have named `2abf8b7e` as an old content of the path were lost with the state rebuild at 13:30.

Files overwritten the same way since 13:27: exactly the three above (checked against the ledger, the lost directory, the 291-file backup (76 files differ from their backup now; 66 are module files I replaced on purpose, 7 are later FEM edits, 3 are these) and the tree against the store). Restored from the lost copies at 14:31 (current content saved first in `C:\t\sync-backup-2026-12-11\displaced-current`), sha of the lost copies verified, and handed to the daemon with `touch`: `lanes/🟦️.ts` is back to 11,831 B including the export, the fixture to 3,533 B, the reconcile file to 16,839 B. They publish as edits newer than the fleet's content.

## 7. Root fix for it

A file counts as a stale copy only if the fleet published its bytes before: `staleBaseVerdictV1(...)==="stale"` is now combined with `publishedBeforeV1(replica, sha256)` (a blob of that hash is in the store), in `🔁️replica/🟦️.ts` (publish step) and in the Rust twin (`publish_paths`, `blob_path(...).exists()`). New work never published has no blob and publishes, however old the file is. Test `🧪️tests/🧓️stale-base.ts`: "only bytes that the fleet published before can be a stale copy"; the existing stale-base and stale-ring tests (11) pass; Rust engine 48 pass, 1 fail (the Windows symlink scenario). One more rule with the same blind spot is left: the jump leftover (`jumpPublishVerdictV1`, a file written before the last snapshot jump is never published); it needs the same published-before test and is not changed here.

## 8. State of the sync at 14:32

- Journal cursors at the head; `converge.json` says `converged`; torn files none.
- Apply queue 975,109 (987,093 after the rebuild): the drain was interrupted by seven daemon restarts since 13:30, each caused by the module code changing (peers edit the replica module all day, and my own re-sync and edits) and each followed by a start-up pass of several minutes (`publish:lstat`, `publish:kinds`).
- 17 local edits wait for the apply of their entries; 129 stale local copies wait to be replaced by the fleet content.

NOT IN SYNC: the replica state was rebuilt at the restart (checkpoint checksum), 975,109 queue entries (about 536,000 loose objects, 275,000 tree paths) are still unapplied and the daemon restarts on every change of the replica module; the 17 local edits of the FEM agents are preserved (backup `C:\t\sync-backup-2026-12-11`) but 14 of them are not yet published.
