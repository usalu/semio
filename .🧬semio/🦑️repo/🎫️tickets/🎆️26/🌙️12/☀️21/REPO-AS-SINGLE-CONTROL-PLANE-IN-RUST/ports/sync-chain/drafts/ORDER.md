# Drafts: base, order, state

Written 23 December 2026. Base `S/c5` = the coordinator's chain copy. "Applies" was tried with `patch -p1 --dry-run`. Nothing below was compiled or run unless a source for it is named.

## The line (apply in this order, each on the one before)

| # | File | Content | Needs | Compiled / run | Replaces |
|---|---|---|---|---|---|
| 1 | `unsaved-apply-rust-tests.patch` | engine tests for 21a | `S/c5` | red run on `S/c6` by the coordinator; the file after step 2 differs, so that run does not count for it | – |
| 2 | `unsaved-apply-rust.patch` | 21a repair: apply mark flushed per batch, nothing is asked after a crash (report in `reapplied.json`), catch-up wait; change sets stay whole on follow and publish; links, set commit and resolution copies are written by one rename; staged `.set-` names never shared | 1. New crate dependency (`replica-engine` → `conflicts`, for its tests), so `Cargo.lock` changes | no (rustfmt parses it) | its own earlier versions; the Rust catch-up part of `hold.patch` |
| 3 | `late-events-rust.patch` | stop before late events, one admission for journal readers, only deletes of paths the late part names wait (`latePaths` 10000), an overtaken own edit is kept under `lost/` with a `stale-base` conflict, one refold per machine, status lines | 2 | no (rustfmt parses it) | its own earlier version |
| 4 | `clock-offset-rust.patch` | own field `clock` in the health record, shown with "unknown" | 3 | no (rustfmt parses it) | its own earlier version |
| 5 | `sync-safety-ts.patch` | TypeScript of set safety, the final apply mark, the rules of late events (late-named deletes wait, one refold, overtaken edit kept in `lost/`), `.set-` names never shared, their tests; replaces `set-safety-ts.patch` and `unsaved-apply-ts.patch` | 4 | single files on the tree it was cut from, macOS only, no type check, not on a fresh copy: late-events 14, person 4, process deaths 20, set sweep 2, blocked 1, set-safety 9, replace-judged 8, change-sets 5, conflicts 14, queued-publish 5, open-stall 8, behind 1, drain 3, boundary 87, apply-mark 4, late-events unit 2, table 40 pass + 22 expected red (conflict entries) | cut file by file against `S/c5` of 09:05 plus 1 to 4 |
| 5a | `reapplied-deletes-rust.patch` | Rust reading of the fixture as step 5 changes it: the row marked `reported` (a delete made again over a file written anew with the same content) is named in the report too | 5 (without it the Rust table test is red on that row; without 5 the patch makes it report a row the fixture does not yet mark) | no (rustfmt parses it); dry run on the line clean | – |
| 6 | `crash-tests.patch` | race tests publish one file per round (a round is one change set) | 5 | not run whole; `an incomplete exact paths hint ...` stays red until `first-walk-ts.patch` (not run with it) | – |
| 7 | `first-walk-ts.patch` | a round held only for the first walk pulls that walk forward, once per start; cases `🚶️first-walk.json` | 5 | `🚶️first-walk.ts` 4 pass (2 red without the repair), macOS, on the tree of 5 | Rust has no such fault: `🏃️daemon/🦀️.rs:526` starts the walk at once while `replica.undiscovered` |

All four apply on a fresh `S/c5` copy and give the tree they were cut from.

### TypeScript beside the line

- Still missing in TypeScript: "a set stays whole" beyond late-named waits (a conflicting, reported or module member on the follow and publish gate), links, rename pass and resolution copies through one rename, the offset judge (`🧭️clock-offset.json`), third-party oracles for `🧳️waiting-sets.json` and `🧺️late-paths.json`.
- Limits of 5: a write is take and link, so a delete between the link and dropping the staged name followed by a crash is undone (named in `✍️apply-mark.json` `limits`); overtaken-edit marks live in memory only.
- `boot-off-ts.patch` (condition 44) is not cut: `../boot-off-ts.unapplied.py <tree> cases|code` holds cases and repair, never applied or run. Same fault in Rust: `🏃️daemon/🛟️supervise/🦀️.rs:424` calls `upgrade_from_store` whether sync is off or not, and reads the switch for `promote_running` only before the thread starts.
- Also seen: the script daemon's own upgrade (`🔁️replica/🟦️.ts` `upgradeNative`) does not look at the switch.

## Other drafts

"In c5" was measured by looking up each added line in `c5`; it is a measure, not a proof. "After line" counts only files the line's scratch tree holds (`🤝️shared-worktree` and the verbs touched). Whether a draft still counts is the coordinator's decision where the last column says open.

Drafts that no longer apply on `c5` are recut **after the chain is live**, not now; "must be cut again" below means then.

| File | In c5 | Applies on c5 | After the line | State as far as `../README.md` says | Still counts |
|---|---|---|---|---|---|
| `first-turn-off.patch` | yes | no | – | in the first turn | no, contained |
| `point1.patch` | yes | no | – | – | no, contained |
| `sync-off.patch` | mostly (75 of 95 lines) | no | – | part of "nothing is written while off" | open: what the other 20 lines are |
| `dec22-cases.patch` | no | yes | no conflict seen | TS green by report, 5 red without the hold | open |
| `expiry-tests.patch` | no | yes | no conflict seen | expiry not wired, not accepted | with `../40-expiry.patch` only |
| `foreign-hold-ts.patch` | no | yes | no conflict seen | TS green by report | yes (hold of foreign files) |
| `jump-lost.patch`, `keep-deletions.patch` | no | yes | no conflict seen | TS green by report | yes |
| `jump-lost-engine.patch` | no | yes | **2 hunks fail** (proof, engine tests) | Rust written | yes, needs rebase onto the line |
| `jump-lost-status.patch` | no | yes | outside the scratch tree, not tried | Rust written | yes; status verb also changed by steps 3, 4 |
| `root-rust.patch`, `root-gate-law-ts.patch` | no | yes | files partly outside the scratch tree, not fully tried | written / TS green by report | yes |
| `rust-module-hold.patch`, `switch-bounded-rust.patch` | no | yes | no conflict seen | – | open |
| `hold.patch` | no | **no** | no | Rust written | yes, but must be cut again; drop its catch-up part (step 2 has it) |
| `blind-journal-rust.patch`, `blind-journal-ts.patch`, `blind-journal.test.ts.txt` | no | **no** | no | Rust written, TS in work | yes, must be cut again |
| `delete-burst-rust.patch` | no | **no** | no | Rust written, TS open | yes, must be cut again (condition for switch-on) |
| `brake-rust.patch`, `switch-on-rust.patch`, `switch-on-ts.patch` | no | **no** | no | drafts | yes, must be cut again |
| `retired-silent.patch`, `retired-silent-rust.patch` | no | **no** | no | in work | yes, must be cut again |
| `catch-up-ts.patch`, `deletion-counter.patch`, `foreign-hold-replica-ts.patch`, `healer-requests-ts.patch`, `hold-ring-rust.patch`, `late-hold-case.patch`, `requests-rust.patch`, `set-safety-red.patch`, `set-safety-rust.patch`, `set-safety-ts.patch`, `tree-writers-rust.patch` (`.md` notes beside it) | no | **no** | no | not named there, or older than it | open |
| `*.wrong-base-do-not-apply` | – | – | – | – | no |
| `returns-*.txt` | run logs, not drafts | | | | – |

Patches beside this folder (`../05` to `../95`) belong to the first turn and its follow-ups; see `../README.md`. The line above does not include them beyond what `c5` already has.

## The apply mark (final)

`.cache/f/applying.jsonl`, one JSON object per line, every line `"version":1`. A line without its newline counts for nothing.

- Before the first write of a batch, flushed: `{"version":1,"rows":[row…],"begun":[path…]}`. `row` = `path`, `hlc`, `operation` (`put`: `sha256`, `bytes`, `executable`; `link`: `target`; `delete`), optional `set`. `begun` names paths whose row is already in the file and that are written again. Rows cover every member of a set of a queued path; only paths whose disk still holds the saved row, only puts whose blob is in the store.
- After the last write and after every folder written to is flushed, flushed: `{"version":1,"written":[{"path","sha256" (null if not a put),"mtimeMs"}]}`.
- A save renames the lines to `applying.saving.jsonl` (appending) and removes it once the rows are on disk.
- Reading: the last row of a path wins. A path in `written` is `written`, a path of an open batch that `written` leaves out is `unwritten`, rows with no `written` line are `open`. A complete line that cannot be read makes every row `open`.
- After a start, for each row newer than the saved row (`✍️apply-mark.json`): disk holds the marked entry → take it as applied. Missing, and it was a delete, or a file existed before, or the batch is `written` → take it as applied (a person's delete stands). `touched` or `other` in a `written` batch → take it as applied (an edit on top). Everything else → leave it. Missing new put of an `open` batch → also listed in `reapplied.json` = `{"version":1,"count","paths","atMs"}`. Rows of a set that did not land whole are left to the set, except missing ones.
- A missing put of a set whose ledger entry is open and whose staged name is gone was placed and removed: it counts as "existed before".
- There is no `unsure` reason and no `--resolve` for it.

## Open in the line

- **Writes that are not one rename:** the publisher's write of a link kept as text (`📮️publish`, `fs::write`; the old bytes are under `lost/` first, a torn file is then an ordinary edit), and the two renames of a case-only rename (a crash leaves a `.case-rename` name). On Windows and other non-unix a link is not written at all.
- **A set that waits can wait for good:** one member that cannot go out (held delete, refused path, open conflict) keeps its whole set, on publish and on follow. `repo replica sets release` still splits a set on request, and so does the automatic release of a retired origin's set.
- **Publisher sets are remembered in memory only:** after a restart the waiting paths are grouped anew.
- **A held member of a published set** holds its companions; existing tests that publish one of two files while the other is held have not been run.
- **Above `latePaths`** (10000 paths in one late part) every delete waits, and status says so. A late part not yet read to its end does the same for that turn.
- **Overtaken edit:** kept only while the file still holds that version and its `lost/` copy can be made. A machine that skips to a snapshot can record a conflict that was none.
- **A snapshot row ahead of the clock** is left out and its journal is not marked read; if the segments are compacted away, the jump repeats every five minutes until the clock is right.
- **Readers that read every event on purpose:** blob reclaim (compaction, operations), undo. The rebuild fold already stopped at the same limit; it does not check its snapshot rows.
- **Rust catch-up wait** treats a late journal as read to its end at the late event.
- **Offset probe:** once an hour per daemon start and after a wake-up, never while off or retired; a case covers that rule, not the daemon loop. A file that is written and removed is invisible to the sync-off test.

## Rust reading of what step 5 changes in shared files (checked by reading)

- `✍️apply-mark.json`: the new `limits` key is ignored (the Rust test reads the file as free JSON); `reported` on the delete row needs step 5a.
- Wording of `status.reapplied` and of the `Reapplied` description: step 5 changes the lines step 2 writes, the placeholders `{count}` and `{paths}` stay, so no Rust change. The new `status.replace.*` and `replace.*` keys have no Rust speaker.
- Also seen: step 5 adds staged `.set-` rows to the boundary fixture and `LocalOnlyPolicy.staged` to its schema; the Rust `staged_name` of step 2 is hand-written and agrees with those four rows by reading, it does not read the pattern.
- Not checked: `🧱️replace-judged.json` (new with step 5) against Rust.

## `boot-off-rust.patch` (not part of the line, condition 44)

Base `S/c5`; a dry run on the line rejects nothing. While the sync switch is off the native code fetches no program from the store (`fetch`, `upgrade_from_store`), marks none (`promote_running`) and publishes no code snapshot (`share_code`, the publish half of `seal`); the switch is read before the work and again right before the write. A program built from the worktree is still staged.
The Rust test plays the shared cases of the TypeScript side. Apply `boot-off-cases.patch` (the fixture `🔇️sync-off.json` and the schema `SyncOffCases`, byte for byte what `../boot-off-ts.unapplied.py <tree> cases` writes) **only if that script has not run**.
Rust has no boot gate: the `gate` cases are played by `upgrade_from_store` with nothing installed, `says` is not checked there, and `fetch` has its own test.
Not built, not type-checked, no test run; rustfmt parses it.
Not covered: the daemon still starts the TypeScript `install` of the boot program with `--store` while off (`maintain`); what that does with the store is the TypeScript side's. A machine with no builder and sync off now answers "the native build waits", not "no native code is in the store".

## `pinned-sources.patch` (not part of the line)

Base `S/c5`, applies on its own. The pinned files of the self-build follow from the manifests of `semio-framework-repo-cli`; a failed build names its first error line in `replica status`.
Not built, not type-checked; rustfmt parses it, the four shared cases pass with the Python reading (`🧬️code/📌️sources/🧪️tests/🐍️.py`).
The installed daemon pins the old way, so it cannot build this repair itself: the first binary with it has to be built from the worktree.

## `history-once.patch` (not part of the line)

Base `S/c5`; also a dry run on the line rejects nothing. A round publishes on one reading of the history (TypeScript read it once per slice and again before publishing), and a path held for the history stays undecided when the history arrives in a round that does not look at it (both twins). The two Rust history tests no longer start a background reader: `.git/reftable` keeps the history unreadable until the test removes it.
Not built, not type-checked, no test run; rustfmt parses the Rust files.

## From `ports/seven-reds` (agent aadd8 of the coordinator), after the chain is live

Both apply on the chain without rejects (dry run on `S/c5`, 23 December 09:36); never run together with it.

| Draft | Order | Note |
|---|---|---|
| `../../seven-reds/retire-resync.patch` | after `unsaved-apply-ts` and `late-events` (same file `🔁️replica/🟦️.ts`) | condition 45. Take the TypeScript part and its case; replace the Rust line by the rule below |
| `../../seven-reds/boot-schema-reads.patch` | any | two boot modules read foreign JSON at import; clears one of the known reds |

Rust rule for 45: the daemon forgets the engine's own record (`retirements`) whenever its view of the retirement changes or the gate opens again after being closed, before the first publish of that turn; the shared case holds "no record read, retired, undone within 2 s, no new files meanwhile" too.

## `retire-resync-rust.patch` (not part of the line)

Base `S/c5`, condition 45. The daemon lets the engine age its remembered retirement record when its view changes or the gate opens again, before the turn publishes; the remembered record stays the answer if the read fails.
Replaces the Rust hunk of `../../seven-reds/retire-resync.patch` (apply that one without it): that hunk only runs in parked rounds and drops the fallback record.
Not built, not type-checked, no test run; rustfmt parses it.
If the line is applied first, take `retire-resync-rust-line.patch` instead: the same change cut on top of it (the plain one conflicts there).
Open window, named as a limit in the shared cases (`🧽️retirement-recheck.json`, `RetirementRecheck`): a retirement recorded and undone between two readings of the daemon changes no view, so nothing is rechecked; a publish before the next follow turn or the 2 s expiry can go out.
