# 🔁 Shared-worktree replica: publish, apply and TypeScript control points (read-only research)

Scope: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica` (paths below are relative to `🔁️replica/` unless stated). Nothing was edited, built or tested. Line numbers are from the files as they are on disk today.

## 1. Journal segment format

- Segments live per origin as `origins/<origin>/segments/<n>.jsonl`, one JSON event per line, at most 4096 events per segment (`📒️journal/🧬️schema/🔣️.json`, `SegmentPolicy`).
- Event fields: `version`, `hlc`, `operation` (`put` | `delete` | `link`), `path`, `base` (sha256 or null), and for put `sha256`, `bytes`, `executable`; for delete/link optional `kind` (`file` | `link` | `reassert`), `executable`, `target`; optional `set` mark. Schema: `Event`, `PutEvent`, `DeleteFileEvent`, `LinkEvent` in the same schema file.
- `hlc` is `<13-digit ms>-<6-digit counter>-<origin>` (`📒️journal/🕰️hlc/🦀️.rs:23-26`). The origin is the suffix of the hlc and the directory of the segment.
- Head record: `{version, segment, bytes, events, hlc}` (`Head` in the schema).

## 2. Publish pass (one function, `📮️publish/🦀️.rs` `publish_pass`, lines 266-941)

Order inside one pass:
1. Gates before any file: `publish_blocked` (`⚙️engine/🧾️proof/🦀️.rs:87`), `lift_resync` (271), register-lag check (272-277), `publish_ground` (278-279), rebaseline hold (281-287: returns every path as `retry`).
2. `reload_ignore` reads `.gitignore` (291, `⚙️engine/🦀️.rs:771`), module warm-up (292).
3. Admission (309-316): a path is admitted only if it is a non-directory, changed (`unchanged`, 362) or reasserted, and `shared(path)` under the rules (`🔏️rules/🦀️.rs`: `ignores`, `sealed`). A path that is no longer shared is silently forgotten from `files` (331), no delete event.
4. Per path, in sorted order (317-890): stamp check against the judged round (323, retry if the file or head moved), object damage checks (376-398), churn gate (401), module gate (402), content hash, then the stale/echo/burst/merge/clash rules (echo 478-484, burst 485-503, unproven/stamp 504-522, merge and clash 655-770, stale-writer and lineage 800-820), then `store_blob` (880) and an event (887).
5. Deletions (897-908): only in the slice that ends the batch. Delete-breaker `admit_own` (904), audit `record_batch` (907), then the events are appended to the own journal in one `append_events_marked` call (925), then manifest/files/bases are updated (929-939).

Daemon-side scheduling (`🏃️daemon/🦀️.rs`, loop body at 480-560):
- watch + hints collected (480-492), `flush` deadline = `debounceMilliseconds` 150 ms after the first queued change (357-359, 492, 505).
- Window publish (497-506): `publish_window` takes at most `publishTurnPaths` = 256 paths, wrapping round-robin (498, 362).
- Authority reassert (508-518): `reassert_authority` with `authority::take` (512).
- Hot set (520-530): every `hotMilliseconds` 300, `hotChunk` 200 paths of a set kept `hotSeconds` 600 (522-524).
- Walk (536-560): when `walk_yield` says due (536), `walk_step` in 50 ms slices (`walkSliceMilliseconds`), then publish in `walkChunk` 2000 paths (548).
- Note: the daemon calls `publish_paths`, which uses `slice = None` (`📮️publish/🦀️.rs:109-112`), so `publishSliceMilliseconds` 2000 is not applied in this loop; the bound is the path count.
- Publish reassert queue (`publish_reasserted`, 942) is a separate entry point; not traced further.

## 3. Numbers in force (schemas)

- Debounce 150 ms, hint 50 ms, poll 250 ms, hot 300 ms, walk every 60 s at 10 % duty (`🏃️daemon/🧬️schema/🔣️.json`).
- Churn gate (`👁️watch-policy/🧬️schema/🔣️.json`, `coalesce`): per path 4 free changes per 60 s window; then hold, first hold 30 s, doubling to a 600 s maximum; quiet 10 s releases; byte budget 4 MiB per 60 s window per path, 32 MiB per 600 s byte window; 20000 retained rows. Exempt classes: `vcs`, `stage-register`, `replica-state` (`.cache/f`). Logic: `👁️watch-policy/🦀️.rs:150-193`.
- Echo revert window 120 s (`🎣️tiers`, `EchoRevertPolicy`).
- Kept burst: 3 files within 2 s (`KeptClashPolicy` burstFiles 3, burstWindowSeconds 2).
- Stale base slack 120 s (`StaleBasePolicy`); publish-ground retry 2 s; register lag check 60 s.
- Blind-put replay: 64 paths per round, 10 s timeout, journal lookup from 32 blind puts (`BlindPutPolicy`).
- Probation after a lifted retirement: 3600000 ms (`RetirementPolicy`); refusals of puts from that origin carry reason `probation` (`🎣️tiers/🦀️.rs:778-780`).
- Delete breaker (`🧯️delete-breaker/🧬️schema/🔣️.json`): window 60 s, maximum 1000 deletes, sample 5; root manifests (`AGENTS.md`, `CLAUDE.md`, `Cargo.toml`, `package.json`, ...) are part of the vacancy rule.
- Staged apply: initial batch 32, adaptive 8..2048; files above 4 MiB are not staged ahead (`🛬️engine-follow/🦀️.rs`, `STAGE_FILE_BYTES`, `stage_ahead`).

## 4. Hold, retry and skip (publisher side)

- `retry` = path kept in the queue and tried again (most gates). `left` = not looked at in this slice. `stale` = local bytes moved to `lost/`, head applied. `echo`, `held_edits`, `collisions`, `faults` are reported.
- Held publishing per path: churn (401), module hold (402, syntax error or a lost export still imported by another module, `🧵️engine-modules/🦀️.rs:51`), object damage (376-398), loose object held (339), queued by manifest (340), conflicted path (554), echo window (479-484), burst (485), blind put without base (`history::keep_held_puts`, 896), stale-writer and lineage (800-820).
- Delete breaker pauses the publish (`self.paused`, `admit_own` at `🚪️engine-gate/🦀️.rs:74-112`); deletes are dropped from the batch and recorded (`.cache/f/quarantine/<origin>.jsonl`). Daemon emits `daemon.delete-breaker` (`🏃️daemon/🦀️.rs:507`).
- Delete blocked by a module importer: `modules::delete_blocks` (`🧵️engine-modules/🦀️.rs:34`).

## 5. Receiver writes (`🛬️engine-follow/🦀️.rs`)

- Order per put: copy the blob into `.cache/f/tmp/<pid>-s<serial>` (verified copy, barrier `blob::barrier`), chmod, then `fs::rename(staged, target)` (around 546-559). Atomic within one filesystem; one file at a time, batches of staged rows, not all at once.
- Skipped if the target is a directory (549) or the blob is missing (`blob-missing` fault).
- Local bytes that differ from the applied content are first copied to `.cache/f/lost/<ms>-<digest>/` (`keep_lost`, 146) and recorded in the ledger; then the head replaces the file. Three-way text merge when a base is available (`merge_text`, `mergeBytes` policy); merged output is written through staged + rename (`install_merged`, 218-223).
- Deletes remove the file and the directories it empties.

## 6. TypeScript processes and what they touch

Declared sidecars (`🗺️topology/🔣️.json`, `sidecars.children`; supervisor `🔁️replica/🧷️sidecars/🟦️.ts`):
- `build-agent`, `build-scheduler`, `build-cache`, `compile-health`: `root: worktree`, script under `🧰️framework/.../🛰️sidecar/🟦️.ts`. They run code from the live worktree and restart when the closure changes (`📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts`, restart logic around 88-90). They did not show any read of journal or `.cache/f` state in my grep, but they do write `.cache/f/sidecars/*` through the protocol (`🧷️sidecars/🟦️.ts:61-62, 84`).
- `fleet-power` (`🔋️power/🛰️sidecar.ts:72-79`): writes `<root>/<self>` and `.calibration` into `.cache/f` (rename). Not publish-relevant (`.cache/f` is `replica-state`, never replicated).
- `fleet-host` (`🚢️fleet-status/🖥️hosts/🛰️sidecar/🟦️.ts:28, 38-39`): writes the host record into `.cache/f` and into `origins/<self>/`.
- `fleet-mesh` (healer, `🧷️sidecars/🚑️healer/🟨️.mjs`): `root: code`, `onRetired: run`. Reads peer attestations and activity (line 86, 91) and can plan `restart-replica` of a wedged peer (line 123). This is the one TypeScript process that can restart another machine's replica; it does not touch the local worktree.
- Index lock reclaimer `🔓️index-lock/🟦️.ts` runs every 30 s and removes stale locks (`index.lock` of git). Not verified in detail.

## 7. TypeScript-written or external files that the Rust daemon reads and that HOLD, SKIP or change publishing

| Control | Who writes it | Read at | Effect |
|---|---|---|---|
| `.gitignore` | any process, any worker | `⚙️engine/🦀️.rs:771-774`; rules `🔏️rules/🦀️.rs:33`; tiers `🏃️daemon/📡️tiers/🦀️.rs:45-46, 86` | Ignored paths are not admitted (`shared`, 314), are forgotten locally (331) and no delete is sent. A changed `.gitignore` forces a full walk (tiers 86). |
| `.cache/f/boot/rebaseline.json` (`REBASELINE_FILE`, `🎣️tiers/🦀️.rs:674`) | Rust `mark_rebaseline` (`⚙️engine/🦀️.rs:488-494`); TS `🔁️replica/🟦️.ts:2536`; TS `🆕️newer-code/🟦️.ts:69` | `⚙️engine/🦀️.rs:806`; pass 281-292, 461-476, 332 | Receive-only restart: every path is retried until caught up (281-287); a local edit that differs from the mesh head is moved to `lost/` and the head applied (463-476); a file gone while manifest has a put is only queued (332). Most dangerous control in this list. |
| `.cache/f/boot/resynced.json` (`RESYNCED_FILE`, tiers 689) | TS `🔁️replica/🟦️.ts:2569` | `🔁️replica/🟦️.ts:2509` | Ends the resync; read by TS only in what I saw. |
| `.cache/f/boot/refold.json` (`REFOLD_FILE`) | not located | `🧾️manifest-proof/🧮️digest/🦀️.rs:9`; `publish_blocked` (`🧾️proof/🦀️.rs:87`) | While `refolding`, every publish returns empty (`publish_blocked`). |
| `.cache/f/conflicts/hold` (opt-in) | operator | `🛬️engine-follow/🔒️holds/🦀️.rs:7-8`; TS `📣️conflicts/🔒️holds/🟦️.ts:43` | Enables held conflicts. |
| `.cache/f/conflicts/events.jsonl` rows with `held: true` | Rust/TS ledger | `🛬️engine-follow/🔒️holds/🦀️.rs:40`; check at `📮️publish/🦀️.rs:554` | A conflicted path is skipped (`continue`) and never published. |
| `.cache/f/conflicts/resolve/*.json` (`keep-local`, `take-theirs`, `merge`) | any process; TS writes it (`📣️conflicts/🔒️holds/🟦️.ts:45-49`) | `🛬️engine-follow/🔒️holds/🦀️.rs:45-55` | Resolves a held conflict. |
| `.cache/f/gates/sets/<id>.json` (`verdict: pass|veto`) | any external tool | `🧳️engine-sets/🦀️.rs:86-88, 303` | A veto (or missing record, when required) holds the change set. |
| `.cache/f/reassert-queue.jsonl` | TS quarantine (`🚧️quarantine/🟦️.ts:102-113`); Rust `keep_reassertions` appends (`📜️engine-history/🦀️.rs:27-44`) | `📜️engine-history/🦀️.rs:8-10`, used at `📮️publish/🦀️.rs:305, 329, 909` | Forces a republish of the named content; reasserted paths bypass unchanged skip (362) and the echo verdict (`revert`, 478). |
| `.cache/f/hints/*.hint`, `*.hook` | any process | `🏃️daemon/📨️hints/🦀️.rs:1, 9` | Adds paths to the publish set (speeds up, does not bypass gates). |
| `.cache/f/quarantine/<origin>.jsonl` | Rust delete breaker | `🚪️engine-gate/🦀️.rs:1` | Holds other origins' deletes; operator confirms or discards. |
| `.cache/f/machine.json` | `🏃️daemon/🔬️selfcheck` and install | `🏃️daemon/🦀️.rs:63-68` | Identity; wrong origin refuses the daemon. |
| `.cache/f/daemon.lock` | daemon | `🔒️lock/🦀️.rs:36` | Single-daemon lock. |
| `origins/<origin>/attest.json` (store) | TS attester | `⚙️engine/🦀️.rs:330-352` | `publisher_held` / `publisher_guarded`: a probation or held origin is folded last (`fold_round`, 262-264). Affects inbound puts, not local publish. |
| `.cache/f/publish-burst.json` | Rust only | `📮️publish/🦀️.rs:64-81` | Holds burst verdicts across a restart. |
| Module text of any `.ts`/`.js` module in the tree | any worker | `🧵️engine-modules/🦀️.rs:10-34, 51` | A syntax error or a removed export still imported holds that module (and deletes). |

## 8. Local edits

- A held local edit stays in the worktree; its bytes are copied to `.cache/f/lost/` before any replacement (`keep_lost`), and the path is queued (`queue.insert`) and the echo of the replaced content is held for 120 s (`echo_restores`, 478-484, 774-780).
- Echo restores: a local write of the content just replaced is held and reverted after the window.
- Clash or stale: the head stays, local bytes in `lost/`, ledger record, `stale-base-write` fault (`📮️publish/🦀️.rs:728-737`, 774-782).
- Merges that cannot be proven clean are held (`hold`), not published.

## 9. Gaps and uncertainties

- I did not confirm which of the TypeScript daemon (`🔁️replica/🟦️.ts`) and the Rust daemon is live on worker machines; the sidecar comments say the Rust daemon replaced the TypeScript one, but `🔁️replica/🟦️.ts` still carries the same logic.
- `refold.json` writer not located.
- The `index-lock` reclaimer and `build-*` sidecars were only checked by grep for `.cache`/journal/replica strings, not read in full.
- Churn policy numbers are from the schema; the logic in `watch-policy/🦀️.rs` was read at 150-193.
