# Change groups: design (23 December, lead: fleet-change-groups)

Basis: the change sets that are live today, plus g1-m03's `🧩️change-set` (round completeness). No second mechanism and no new journal format. What is missing is (a) a boundary that follows the change instead of the clock, (b) a check before publishing, (c) a receiver that never gives up into a partial state, (d) a way to see and take back a group.

## 0. Terms

A **group** is one set of file operations (put, delete) that belong together. Its states: `open` (authored, nothing visible), `waiting` (held back, with a reason), `published` (left as one set), `taken-back`. Every transition is one appended event in `.cache/f/groups/events.jsonl` of the author's machine; the current state is a fold of it.

## 1. What is a group, and who decides

| Source | Boundary | Reaches workers |
|---|---|---|
| `repo land` | the changeset: every landing is one group | now (TypeScript) |
| `repo land change begin / publish / status / abort / undo` (also over MCP) | what the agent puts into the change's stage | now |
| Publisher's closure rule | a round also takes every unpublished local file it references: importer → new file, manifest → members and lock, deletion → referrers; a round whose reference has no file yet stays back | next binary (extends m03's `Waiting` and the module hold) |

People and tools that know nothing of groups: today their edits go out as before (the round set). With the closure rule they become safe by default: a half change waits, is named, and is never dropped. It is bounded: after 120 s it leaves with a finding (m03's rule), because a tree with a broken reference on purpose must not block a machine.

## 2. The journal

Unchanged: `set: {id, size}` on each event; hashes and bases are on the events; `size` seen = complete. Old readers refuse unknown fields, so nothing is added to events. Name, author, reason and check verdict live in a **group record** next to the journal, `origins/<origin>/groups.jsonl` (`{event, group, members: [{path, sha256, base}], author, atMs, verdict}`), which old engines never read.

Size: 2 to 256 files, 64 MiB (the live limit). `publish` refuses a larger change and names the split. Raising it needs the next protocol level and uses the same gate the set mark already uses (`fleet_reads_sets`); no compatibility code.

## 3. Publishing as one set with today's binaries

`publishGroupV1`: hold → write → check → release.
1. Append one held row per path to `.cache/f/conflicts/events.jsonl` (`reason: change-group`, `hlc` = group id), in one write.
2. Write the puts from the stage into live (temp + rename). Deletes are **not** made yet.
3. Re-hash: a member whose bytes are not the written ones was hit by an incoming put → stop, report, restore nothing that is not ours.
4. Append the resolved rows in one write, remove the deleted files, drop one hint file. All members reach one publish round → one set.

Hold time is the time of writing (seconds). A crash leaves held rows: the files stay unpublished, `status` shows the group as `waiting (interrupted)`, `publish` resumes it, `abort` puts the bases back and releases. Proven with both running binaries (step 1).

## 4. Applying

Today: per file atomic exchange, roll back on I/O error. Not atomic across files for a reader.
- **Now (TypeScript):** a build or promotion takes a *consistent cut*: it records the length of `.cache/f/sets/ledger.jsonl` before sealing its inputs and refuses (waits, "a change is being applied") if the ledger then holds an open `set-applying`, or gained a row naming one of its inputs. Cheap: one file tail.
- **Next binary:** (1) an incomplete or conflicted set is never applied in parts: `abandon` and the 900 s horizon no longer release it, it stays aside, named, until complete or every member superseded; (2) the set table is persisted and `set-applying` without an end is rolled back at start from `undo/`; (3) a clean three-way merge of a locally edited member counts as ready; otherwise the whole set waits and the conflict names both sides; (4) Rust emits the set progress events the TypeScript twin already has.

Local edits are never overwritten: (3).

## 5. Check before publishing

Runs on *published tree + group* (live, overlaid with the stage), only on what the group touches and on the importers of what it removes. Order, cheapest first: parse (also double declarations) → references and named exports → manifests: members, path dependencies, features → lock matches (`cargo metadata --locked`, only if a manifest or lock changed) → sealed code bundles of touched entries. Reuses the detection of `missing-half` (fleet-native-green); one implementation, two callers. Budget: seconds; progress and cancel.

Failure: nothing leaves, the group is `waiting` with file, line and reason, stays in its stage, survives restarts. Publishing knowingly: `publish --anyway "<reason>"`, recorded in the group record and shown to receivers.

Also flagged: a member whose new bytes equal an **earlier** version of the path (stale writer, the tug-of-war case) needs `--anyway`.

## 6. Two machines, same files

Order is the journal's hlc. A group is authored on the bases it was checked out with; `publish` rebases against live (land's rule): clean merge → check again → publish; else `waiting (base moved)` with both authors. Two groups that are each right and wrong together: each check runs against what is already applied, so the later one fails; a simultaneous pair is found by the receivers' promotion, which names both group ids, and either is taken back. No locks, no central queue (the hub's landing queue stays as it is, for landings).

## 7. Taking a group back

`repo land change undo <id>`, from any machine: reads the group record and the base blobs from the store and publishes a **new** group restoring them. A member changed again since is listed and left (`--anyway` includes it). Undo of undo works.

## 8. Visibility (English and German, no default)

`repo land change status`: own and incoming groups, state, age, what is missing, who. Waiting > 60 s: finding in the health record, `why-not-ready` names the group, one `repo fleet agents send` to the author (once per group and reason).

## 9. Velocity

| Measure | Source |
|---|---|
| edit → visible on others | `set-applied` time minus hlc of the set, per receiver ledger |
| sets that fell apart (abandon, release, conflict leave) | ledger and conflict log |
| minutes of fleet-wide stops | promotion records and ticket |
| refused landings caused by someone else's change | `landings.md` |

A group adds the check (seconds) to the author's publish and nothing to anyone else.

## Invariants and proofs

1. A receiver never shows a part of a group. 2. No group is ever lost. 3. No local edit is overwritten. 4. All machines converge under reorder, repetition, loss, crash, clock drift. Proof: a language-agnostic scenario file (the 11 cases plus generated ones), run by a TypeScript simulation over the real verdict functions, with an independent Python oracle; the publish protocol of §3 additionally against the TypeScript replica twin and, where a sealed binary is present, the Rust daemon on a scratch store. Today's rules violate 1 (abandon, horizon, conflict leave) and 3 is only "kept in lost/": the simulation shows them red until §4 of the next binary.

## Build order

1. `🧩️change-group` (schema, fold, publish protocol), tests. 2. `repo land` applies through it. 3. `change` verbs and check. 4. Consistent cut. 5. Simulation and measurements. 6. Rust part of §1 and §4, staged on top of history-paths-port-stage and m03's change set, for the next binary.

## Decisions after the attack (`change-groups-attack-2026-12-23.md`)

| Hole | Decision |
|---|---|
| A1 release racing a publish pass splits a group | All rows in one write. Remaining split is **best effort until the next binary** (measured 4 of 30; the rest follows within a second). Binary: read the holds once per pass, one call and one set per group. |
| A2 per-file gates drop one member | Binary: one refused member holds the group. |
| A3 undo from another machine is reverted by the burst guard | `undo` waits for the binary; not built in TypeScript. |
| A4 check sees local, unsent files | The view leaves out the unsent files the daemon reports. Only five are listed; the full set needs the binary. |
| A5 120 s expiry sends half changes | Guard holds a source up to 15 min, a `Cargo.toml` 120 s (many authors share it), then sends and reports. |
| B1 other rows displace a hold | Holds are taken again every guard turn; a path with a real conflict is refused; one lock around opening. |
| B2 torn rows | One write, torn tail closed first, rows confirmed and rewritten. |
| B4 consistent cut misses unmarked applies | **Dropped** from the TypeScript stage. |
| C the log grows and the daemon parses all of it per path | Closed group rows are removed after each release. |
