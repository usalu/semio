# ATM: base-content guard and atomic change sets (design, 14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica, T = this ticket folder.
Drafts, vectors, oracle and texts of this design: `T/atm/` (see section 10). Product files are not touched while FLIGHT 84 flies.

## 1. Problem, as found in the code

1. The follow turn applies the manifest head of one path at a time (`R/⚙️engine/🛬️follow/🦀️.rs` `follow_within`, then `R/🛬️engine-follow/🦀️.rs` `put`/`link`/`remove`). A caller can land without its callee.
2. `put` decides what to do with a local file that differs from the applied row by age and by the register: `is_older_copy` (mtime against the entry hlc, with a store lookup), `is_base` (local hash equals the recorded base or a lineage ancestor), `merge_local`, else `hold_back`. The age branch overwrites a local file (bytes to `lost/`) that the clock says is old. A peer put is never checked against the content the receiver holds when the receiver's file equals its applied row: a stale writer (an author who edited an older version) replaces newer content of a file the receiver never touched.
3. `keep_local` makes the incoming entry the known state, so the next publish hashes the kept file, finds it different and publishes it on top of the incoming content: a kept edit is later asserted as derived from content it never saw.
4. The rebaseline rule (`rebaseline_edit_verdict`) is a second, separate answer to "is this file work or a stale copy".
5. Events carry `base` already (`Event.base`, TS `FleetEventV1.base`) and the fold keeps `bases` and a lineage (`R/⚙️engine/🧬️lineage/🦀️.rs`, in memory only). The data for the guard exists; it is not used at apply time.

## 2. Principles

Content, not clocks: no mtime or hlc heuristic decides whether a local file is work. Event-sourced: a refused put is a recorded event with a state, never a silent drop; the read model (open conflicts per path, sets per id) is a fold. No CRDT, no merge-by-default: a conflict waits for a decision. Local first: the guard reads only local files and the local register; no network round. Both twins: schema `M/🎣️tiers/🧬️schema/🔣️.json`, Rust and TS functions, one fixture, one independent Python oracle.

## 3. Base-content guard

### 3.1 Rule (schema `BaseGuardCase`, pure function `base_guard_verdict` / `baseGuardVerdictV1`)
Content ids are sha-256 of the bytes (a link: sha-256 of its target text), `null` is absent. For an inbound put, link or delete of a path, with `incoming` (null for a delete), `base` (the event's base), `local` (hash of the file now), `applied` (hash of the row this replica last applied), `relation` and two flags:

| # | Condition (first match wins) | Verdict |
|---|---|---|
| 1 | `local == incoming` | `same` (learn the row, write nothing) |
| 2 | `local` and `applied` both absent | `apply` (the path is new to this machine) |
| 3 | `local` absent, `applied` present | `local-deleted` (conflict), or `set-back` when `staleTree` |
| 4 | `local == applied` (no local edit) | `stale-base` (conflict) when `relation == ahead`, else `apply` |
| 5 | `local == base`, or `published` (the bytes are a version the fleet stored) | `apply` |
| 6 | otherwise | `set-back` when `staleTree`, else `diverged` (conflict) |

`relation` = lineage order of `applied` against `base`: `same`, `behind` (applied is a strictly older version of the path: a catch-up), `ahead` (applied is newer: the author never saw it), there is no `unknown` (see 3.4): a base that is absent over a file the fleet published is `ahead`, a stale writer. `published` is a lineage lookup of the local hash (a version of this path the journal or manifest ever recorded; it replaces the store lookup of `is_older_copy`), `staleTree` is the declared reset (`rebaseline_edit_verdict == set-back` while the replica is receive-only).

Why not the literal "base == local": a receiver applies the manifest head, not every event; intermediate versions are folded away (or compacted into a snapshot), so a replica that is two versions behind sees base B while its file is still A. Rows 4 and 5 are that catch-up. The cases the literal rule exists for are rows 4 (stale writer), 6 and 3. A put whose base equals the content the receiver holds is the exact fast-forward and always applies.

### 3.2 What a conflict does
The local file is never touched. The incoming blob stays in the store (retrievable by hash). Per receiver an event `conflict-detected` is appended to the local conflict ledger (existing `conflicts.json` machinery, `R/📣️conflicts`, record gains `reason` in {diverged, stale-base, local-deleted, set}, `setId`, `state` open|resolved; `winner` is this machine, `loser` the incoming put, `baseSha256` the event base). The path is settled for the incoming hlc in the queue (like `dropped`) so the apply does not spin, but it is NOT unappliable: a conflicted replica still counts as `sync_complete` (it is fit to judge probation; LIFT5 receiver authority is unchanged). A conflicted path is not published until resolved (otherwise the kept edit would be asserted on the incoming content, see 1.3): `keep_local` no longer calls `learn(incoming)`; the applied row stays the old row.
Resolution is a command, one event each, `conflict-resolved{choice}`:
- `keep-local`: the applied row becomes the incoming head (no write); the next publish sends the local file with `base = incoming`, a clean fast-forward for everyone.
- `take-theirs`: local bytes are stored by hash and kept under `lost/`, then the incoming content is applied.
- `merge`: the existing clean three-way merge (`merge_local`, `R/🔀️merge`) over `applied`; on success the merge is written and published on `incoming`; a clash stays open. Auto-merge on arrival is removed: a merge is a resolution, chosen by the user.
New CLI verb on the existing `conflicts` command (`R/⌨️command`): `--resolve <path> --keep-local|--take-theirs|--merge`.

### 3.3 Reconciliation with what exists (replace, do not keep both)
| Existing | Fate |
|---|---|
| `older_copy_verdict`, `OlderCopy`, `is_older_copy` (Rust tiers + engine-follow), `olderCopyV1`, `olderCopyVerdictV1`, schema `OlderCopyCase`, fixture `olderCopies`, `🧓️older-copy.json`, `🧪️tests/🧓️older-copy.ts`, the two call sites (`engine-follow put`, `⚙️engine/🦀️.rs:1077` exempt-path guard) and `materialise/🟦️.ts:424` | Deleted. Row 5 (`published`) is the content-based form of their only safe part; their age/slack/floor heuristics are gone. `STALE_BASE_POLICY` stays for the publish side (`stale_base_is_stale`: a local write that predates its base is not published), which is a different decision. |
| `is_base` (local equals recorded base or lineage knows it) | Folded into rows 4/5 (`relation`, `published`). |
| `rebaseline_edit_verdict` (RebaselineEditCase, FXT) | Kept as the one input `staleTree`; its call sites in `put` (`receive_only && !edited_after_rebaseline`) collapse into the verdict. `rebaseline_verdict` (publish/hold/restore of the register compare) is untouched. |
| `merge_local` on arrival, `hold_back`, `delete_loss` | `hold_back` becomes `conflict-detected`; `delete_loss` becomes the `local-deleted` row; the merge moves to the `merge` resolution. |
| Ring holds, probation, HLD held puts, publish gate | Unchanged. They decide at fold time what enters the manifest (fleet-wide, per author); the guard decides at apply time what touches this disk (per receiver, local file). A put that is held never reaches apply. |

### 3.4 Persisted lineage (closes the gap; approved by the coordinator)
The lineage is a read model folded from the journal and the manifest, never a memory-only table. Event-sourced: every folded put contributes the edge `base -> sha256` of its path with its hlc; the local ledger `.cache/f/lineage/<shard>.jsonl` appends one row `{path, sha256, base, hlc}` per new edge (idempotent on `(path, hlc)`, sharded by path hash, bounded per path by the newest 256 versions, compacted by rewrite). A restart rebuilds the table from the ledger, then folds the journal segments after the ledger cursor; a missing or damaged ledger is rebuilt from the retained segments plus the snapshot. Snapshots (compaction) carry for every live path the tail of its chain (newest 64 `sha256` in order), so history older than the retained segments is still ordered; this is a new field of the snapshot schema, the only wire change besides `set`. `relation(applied, base)` is the order of the two in that chain (`same`, `behind`, `ahead`); `published(local)` is membership of the local hash in it. Consequences: `unknown` no longer exists as an input, and a local file that differs from every published version of the path is never applied over (row 6: `diverged`, or `set-back` under a declared stale tree). Lineage rows are local state (not shared); two receivers derive the same chain from the same journal.

## 4. Atomic change sets

### 4.1 Wire format (schema `M/📒️journal/🧬️schema/🔣️.json`, protocol 4)
Events gain one optional property `set`: `{"id": "<hlc of the first member>", "size": n}` (2 <= n <= 256). The id is the hlc of the first member, so it is unique without a new id space; the origin is part of the hlc. Members are appended in one `append_events` call, so a receiver normally sees all lines together; a torn append is a partial set and is handled by the wait. `event_shape` (Rust `📒️journal/🧾️event`) and the TS shape check strip `set` before the existing count-based shape check, so only one place learns the field. `Event` gains `set: Option<SetMark>`. A compaction snapshot keeps entries, not marks: history older than the snapshot is never gated.
Protocol: `REPLICA_PROTOCOL_V1` becomes 4 (`📶️protocol`), `fleetReadsSetsV1` (like `fleetReadsReassertV1`) gates publishing marks until the whole live fleet advertises 4; readers of protocol 3 would reject the line. Until then the publisher publishes unmarked, which is today's behaviour.

### 4.2 Publisher (schema `SetPlanCase`, `set_plan` / `setPlanV1`)
One `publish_paths` call is one quiet window (the daemon flushes after `debounceMilliseconds` without a new touch). Its put, link and delete events of shared ordinary paths form change sets: members in path order, at most `maxMembers` 256 and `maxBytes` 64 MiB per set (a bigger window splits into several sets in path order), `.git/` and `.cache/` paths and any file above `maxBytes` stay unmarked, a chunk of one file stays unmarked. Deletes are minted in the same block as the puts (today they get their hlc after the first append): `publish_paths` mints all hlcs first, assigns the marks, then appends puts and deletes. Blobs are stored before any line, as today. `stale`/ring/publish-gate checks run per path before grouping, so a set only holds publishable members.

### 4.3 Receiver
New sub-crate `R/🧳️engine-sets` (`semio-framework-replica-engine-sets`) with `Sets` (fold register, phase per set), the stage/commit procedure and the trait `SetHost` that the engine implements; the engine keeps only the fold hook and the gate call in `follow_within` (it stays at 207 of 262 KiB; the new crate has its own 256 KiB budget, like `engine-follow`). TS twin: `R/🧳️change-sets/🟦️.ts` (the 360 KB replica `🟦️.ts` only calls it).

1. Fold: every event with `set` registers `(id, size, hlc, path)` in `Sets`; first sight time is recorded (monotonic local clock).
2. Gate: in `follow_within`, before `put/link/remove` of a path whose manifest hlc is a member, the set is evaluated once per turn with `set_verdict` (schema `SetVerdictCase`). Member partition: `missing` (event not folded, or blob not in the store or not verified), `ready` (blob present, guard verdict apply/same/set-back), `conflicts` (guard verdict conflict), `superseded` (the manifest holds a newer hlc for the path), `foreign` (path not shared or refused by `link_refusal`). Verdicts, first match: `release` (nothing live left, or the set is older than `horizonSeconds` 900 by its hlc: history catch-up is never gated), `conflict` (any member conflicts: the whole set is held and never times out into a half-landed tree), `wait`/`escalate`/`abandon` (a member is missing: below `waitSeconds` 60 wait, from 60 s escalate = fault `set-incomplete` naming the members and blobs requested again, from `abandonSeconds` 300 abandon = event `set-abandoned`, the members then apply one by one, each under the guard: convergence beats atomicity after the bound), `veto` (the gate refuses, 4.5), `apply`.
3. Apply (all or none), in `R/🧳️engine-sets`: (a) stage: every member's blob is copied and verified into `.cache/f/sets/<id>/<n>` (same `copy_verified` as `put`, bounded by `budget.room`; progress after each member); (b) judge: every member's guard verdict is recomputed on the files as they are now (staging takes time); any conflict discards the staging and holds the set; (c) commit, directory-atomic where the platform allows it: members are staged BESIDE their targets (same directory, name `.<name>.set-<id>`, so every rename is on one file system), and the set is announced in progress in the local event log (`set-applying{id, members}` fsynced to `.cache/f/sets/ledger.jsonl`) before the first rename. When all live members share one directory whose other entries are few (`dirSwapEntries` 64) and the platform has an atomic exchange (Linux `renameat2` RENAME_EXCHANGE, macOS `renamex_np` RENAME_SWAP) the whole directory is staged as a sibling `<dir>.set-<id>` (unchanged siblings hard-linked, members new) and swapped in one syscall; a set spanning directories does one pass of renames (members first, each previous file moved to `undo/` first, deletes last) and Windows, which has no exchange, always takes the pass. The register rows are learned after the last rename; (d) `set-applied` is logged, staged leftovers removed. A failed rename rolls back from `undo/` (event `set-rolled-back`). A crash between `set-applying` and `set-applied` finds the open event at boot: the blobs are in the store, so recovery rolls forward (re-run commit, idempotent), through the existing torn-apply recovery (`restore_torn`).
4. What is honest: a set is atomic for this replica's register and for tools that read `.cache/f/sets/*/applying.json` (the compile gate waits on it); a process that reads the tree during the few milliseconds of the rename phase can still see a mix. The window is the commit phase only, not the transfer.
5. Cancellation and progress: the stage phase checks `budget.stop` between members and on cancel removes the staging and applies nothing (`sets.cancel.staging`); the commit phase is not cancellable once begun (finishes so the set lands whole, `sets.cancel.applying`). Progress is written to the activity record next to `applied`: `sets: {open, waiting, staging {id, done, count, bytes}, held}`, texts in 6.

### 4.4 Interplay
A set member that the guard conflicts holds the set; resolving each conflict (3.2) re-evaluates the set. `keep-local` of a member removes it from the set as `superseded` by the resolution row. The probation, retirement and publish-gate checks run at fold time per origin and are unchanged; a retired origin's set is held at fold like its puts. Rebaseline: receive-only replicas gate nothing older than the horizon, and their file verdicts use `staleTree`.

### 4.5 Compile gate hook (designed now, built later)
Each set has a gate record `.cache/f/gates/sets/<id>.json` `{version, id, verdict: pass|veto, reason, atMs}` written by any external tool (language neutral file contract, schema `SetGateRecord`). Policy `gate.required` (default false): when false only a `veto` record blocks; when true a `pass` record is needed. The staged tree under `.cache/f/sets/<id>/` is what the compile gate builds against (an overlay of the staged files on the live tree). The gate is read after judge (b) and before commit (c); `vetoed` is the input of `set_verdict`. The veto has the gate's own bound; the set stays held and visible (`sets.veto`) until the record changes or members are superseded.

## 5. CQRS summary
Commands: publish (writes marked events), resolve (conflict verbs), gate record (external). Events: journal events with `set`, `conflict-detected`, `conflict-resolved`, `set-staged`, `set-applied`, `set-abandoned`, `set-rolled-back` (local ledger rows, `R/📣️conflicts` and `.cache/f/sets/ledger.jsonl`, bounded like the conflict ledger). Read models: open conflicts per path, sets per id with phase and missing members; both rebuilt by folding the ledgers and the manifest (no state outside them).

## 6. Texts
`T/atm/atm-texts.json` (en, de; no default language; placeholders `{path} {origin} {set} {count} {missing} {ready} {seconds} {incoming} {local} {choice} {reason}`): keys `conflicts.base.diverged|stale-base|local-deleted|set|resolved`, `sets.progress.waiting|staging|applying|applied`, `sets.escalated`, `sets.abandoned`, `sets.veto`, `sets.cancel.staging|applying|rolled-back`. They merge into `R/📣️conflicts/📖️texts/🔣️.json` (conflicts) and `R/📖️texts/🔣️.json` (sets).

## 7. Test plan (test first, language agnostic first)
1. Shared vectors `atm-vectors.json` -> tiers fixture (`baseGuards` 24, `setVerdicts` 16, `setPlans` 8): Rust tiers test, TS tiers test, Python oracle (independent formulation). Done against the oracle and the TS draft; Rust draft written, unrun.
2. Engine scenarios (Rust `⚙️engine/🧪️tests`, TS `🧪️tests`): (a) a stale writer's put over an untouched file is a conflict and the file is unchanged; (b) a catch-up two versions behind applies; (c) a local edit plus a peer put is a conflict, the local bytes unchanged, nothing published until `keep-local`; (d) a set of three files with one blob missing applies none, escalates at 60 s, abandons at 300 s (injected clock); (e) a set with one conflicting member applies none; (f) a complete set applies all and no reader of the register sees a subset; (g) cancel during staging leaves the tree untouched; (h) crash in commit rolls forward; (i) a publisher quiet window of 5 files yields one set id, 300 files two; (j) protocol 3 in the fleet publishes unmarked.
3. Third-party validation (CLAUDE.md): the staged commit is cross-checked against `git` as an independent applier: the same member list applied by `git apply`/`git checkout-index` into a scratch tree must give the same tree hash as the set commit (fixture of three files).

## 8. Files an implementation touches (install request list)
Schema: tiers (BaseGuardCase, SetVerdictCase, SetPlanCase, SetPolicy, SetGateRecord; remove OlderCopyCase), journal event (set), conflicts record. Rust: tiers, journal event + compaction/snapshot constructors of `Event`, new `🧳️engine-sets` (Cargo.toml, workspace, Cargo.lock, build-owners), engine (fold hook, gate call, publish grouping, remove older copy), engine-follow (`put` verdict, `is_older_copy` removed, trait accessors), daemon (activity progress), protocol. TS: tiers, journal, `📶️protocol`, new `🧳️change-sets`, materialise, replica `🟦️.ts`, `📣️conflicts`, `⌨️command`. Tests, fixtures, python oracles, texts.

## 9. Risks and open points
- Struct growth: `Event.set` touches every `Event {..}` literal in Rust (journal, compaction, engine, tests); a mechanical edit, but wide.
- Lineage persistence adds a snapshot field and a local ledger (3.4); rebuild cost on a damaged ledger is a fold of the retained segments, bounded by the apply budget and cancellable.
- Directory swap needs hard links and an exchange syscall; it is skipped on other platforms and for big directories, falling back to the single rename pass.
- Abandon after 300 s trades atomicity for convergence; a policy value, in the schema.
- A conflicted set blocks only its own paths. A fleet-wide stall is impossible; a stuck set is visible (`sets.*`), never silent.
- Old receivers (protocol 3) are protected by the protocol gate, not by parsing.

## 10. Artifacts in T/atm
`atm-vectors.json` (48 shared vectors, relation has no `unknown`, hand listed by `make-vectors.py`), `atm-oracle.py` (independent, 0 mismatches), `atm-tiers.ts` + `atm-tiers.test.ts` (TS draft and its vector test), `atm-tiers.rs.txt` (Rust draft, not compiled), `atm-texts.json` (en/de).
