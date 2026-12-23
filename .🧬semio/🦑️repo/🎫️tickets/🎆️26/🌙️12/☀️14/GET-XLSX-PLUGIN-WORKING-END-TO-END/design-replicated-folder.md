# A folder document on two machines

Status: design and law only, not implemented (2026-12-23). The compare-and-append lock of stage `cas` covers one machine.

## What happens today

| Case | Result |
|---|---|
| The repository's replica, document in `<folder>/.semio/events.semio` | Not replicated: the root `.gitignore` ignores `/.semio/` and `**/.semio/`, and the replica publishes only what git would not ignore. Each machine keeps its own log. Nothing is overwritten; the two documents silently drift apart. |
| The repository's replica, document in a tracked file (`file://` binding) | Last writer wins per file (`🤝️shared-worktree/README.md`, "Two writers of one file"). The losing bytes go to `.cache/f/lost/<hlc>/<path>` and the conflict ledger records them (`repo replica conflicts --show`). Binary files are not merged. The document does not know: its edits are gone from the file. |
| Another sync tool carrying `.semio/` | One log replaces the other (or a conflict copy is made beside it). The loser's edits are gone from the log that is read. |

The reading side does not see divergence in any of these: a replaced log is internally valid (checksums pass) and there is no lock between machines.

## Design

1. **Keep what this machine wrote.** After an append is acknowledged, the writer stores the archive in a record that is never replicated: `<machine-local data>/folder-documents/<sha256(folder path, document id)>.written` (outside the folder, so no sync tool carries it). One record per document; replaced by each later write.
2. **Check on every read.** A read compares the edit and transition ids of the stored archive with those of the record. Stored contains them: nothing to do. Stored lacks some: the log was replaced or rewound by someone who did not hold them.
3. **Merge on read.** The missing side is merged by the ordinary merge (the record's history into the stored one; native `merge_diverged_folder`, browser `documentArchiveReplaced` with the record as a second input) and appended. The program says so once (en/de): "Changes from this device were missing in the folder and have been added again." / "Änderungen dieses Geräts fehlten im Ordner und wurden wieder eingefügt."
4. **Never drop silently.** When the histories cannot be merged (another initial snapshot, other members), the record is kept, the document says so and offers it as a file.
5. **Deliberate removals.** History is append-only (undo appends a transition), so "lacks ids" is never a legitimate edit. A person who deletes or replaces the document file on purpose answers the notice with "discard"; only that removes the record.

A digest chain in the log (each put naming the digest it is built on) would let a reader see that two puts share a base. It cannot bring back a branch that is no longer in the file, so it adds nothing to recovery and is left out.

For the tracked-file case the same check applies with the file in place of the log. For the ignored `.semio/` case nothing is lost, but sharing needs a decision: replicate document logs (then rules 1 to 4 apply) or say in the UI that a folder document is per machine.

## Law (language-neutral fixture, Rust and TypeScript)

`📇️archive-compare-and-append/🧫️fixtures/🔀️replicated.json`: two machines A and B hold copies of one folder; each row names their edits, the order of appends and which file the replication keeps.

- A and B append, A's file replaces B's: B's next read yields the union, and B's log holds it afterwards.
- The same with B winning, and with three rounds in both directions: both machines end with the same set.
- A machine that was closed while its file was replaced: the union appears at the next open.
- A replacement with another initial snapshot: nothing is merged, the record stays, the state is visible.
- A record is removed only after the stored archive contains its ids, or on "discard".
- Third-party oracle: the union of ids computed by the Python fixture reader matches both implementations.
