# 📚️ Long histories: the 8,192 bound, SQLite rows, the hub

Read on 2026-12-24. Everything here is by reading; nothing was compiled, run or measured.

`C` = `🧰️framework/🔨️modules/📡️replication/🔗️causal`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `Q` = `O/🏪️store/⚙️engine`, `X` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END`

## Failures first

The claim holds. A document takes at most 8,192 causal identities for its whole life.

1. **A change made at the bound is shown and then lost** (typed publication with a folder or hub attached). The edit is committed, then `flush_published_apply_batch` marks its operations in the graph, the graph is full, and the error returns before the operations are queued (`Q/🎞️live/📥️lifted/🏪️store/📣️replay-invalidation-announcements-and-transactions/🦀️.rs:100-126`, caller `O/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs:340-345`). Folder, hub and peers never get it.
2. **Undo and redo change the screen and then fail.** The stacks and the log change first, the graph second (`Q/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs:189-199` and `:232-251`). Nothing is sent.
3. **The words are technical and English only:** `validation failed: mutation dag fixed capacity exhausted` (`C/🦀️.rs:450`) as fault `plugin.internal` (`O/🔌️plugin/📤️fault/🦀️.rs:17`). The shell has only a general text for that code (en "Internal plugin runtime fault", de "Interner Plugin-Laufzeitfehler"); which of the two texts a person sees was not traced. No freeze was found.
4. **A document can stop opening.** Reopening counts more than the live session: an edit of several operations is its edit id and each operation id (`Q/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:44-61`), while the live path counts the operations only. 4,096 two-operation edits are accepted live (8,192) and are 12,288 on reopen. Refusals: the runtime seed (`:24-26`), hydration (`O/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/✉️edit-decoding/🦀️.rs:90`, `:187`), replay initialization (`O/🏪️store/🏗️initialization/🔁️replay/🦀️.rs:559`).
5. **Nothing frees an identity.** A checkpoint is one more identity. `compacted_history` drops old head records only (`O/📡️spr/📜️history/🦀️.rs:943`); folder-log and database compaction drop superseded records. Opening seeds every edit and transition of the log again.
6. **A peer at the bound refuses the others' work:** remote insertion answers `Capacity` (`C/🦀️.rs:589-591`, `Q/🧳️bundle/🦀️.rs:669-675`).

## Where the bound is and what counts

`MUTATION_DAG_CAPACITY = 8_192` (`C/🦀️.rs:139`), checked at `:589` (insert) and `:633` (seed). One graph per store (each document, each composed member). Each replica holds its own graph over the same history, so it is a property of the document, not of an author, a window, a session or a process.

| Counts | Identities |
| --- | --- |
| one command or drag that yields one operation (a translate drag of any selection is one leaf) | 1 (operation id = edit id, `Q/🎞️live/📥️lifted/🧾️document/🦀️.rs:27-34`) |
| one edit of n > 1 operations (fill, delete, skew of n layers) | n live, n + 1 after reopening |
| undo, redo, checkpoint, branch, check-out, repin, supersede, load | 1 each |
| every author and replica | all of them |

A local store with no backbone does not mark typed publications (`flush_apply_outbound` returns early), so it can pass the bound live and meet it at reopen; whether any shipped Draw surface runs without a backbone was not checked.

Tests: `fixed_causal_authority_rejects_capacity_plus_one…` (`C/🧪️tests/🔬️unit/🦀️.rs:136`) and the runtime-seed test (`O/🏪️store/🧪️tests/🌈️bin-03/🔬️unit/📸️group-envelope-read-canonical-revision-and-remote-ingest-laws/🦀️.rs:232`) assert the refusal. No test says what a store or a person sees at 8,193, and none reopens a long history.

## SQLite export

`max_rows = 1_000_000` (`🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model/🦀️.rs:151`), checked per inserted row (`…/🧩️artifact/🦀️.rs:130`). Draw writes one row per number (`✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:45-46`). A filled path layer costs about 16 rows plus 4 per line segment and 9 per cubic segment:

| Segments per path | Path layers that fit |
| --- | --- |
| 5 lines | about 27,000 |
| 18 cubics | about 5,500 |
| 20 cubics | about 5,100 |

So "5,500" holds for paths of about 18 cubic segments, not for every drawing. Beyond it the export fails with `relational SQLite resource limit: rows` (English only); the document is unchanged. No test at the limit was found.

## Hub

- No per-document operation count was found; the hub does not use the causal graph above.
- One batch: 8,192 envelopes (`🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:153`). One command 8 MiB, payload 256 MiB (`O/🛢️db/🆔️ids/🦀️.rs:190`). One authority operation 80 MiB (`🌎️hub/🗿️artifact-authority/🦀️.rs:25`).
- **Memory grows for life:** the database engine keeps every envelope in `applied: HashMap` (`O/🛢️db/🗿️artifact/⚙️engine/⚙️config-index-backlog-and-open-rejection/🦀️.rs:59`) and rebuilds it from the whole log at open.
- The history replay query stops at 8,192 operation ids, 4,096 entries, 15 MiB (`O/🛢️db/🗿️artifact/📜️history/🧭️replay-limits-view-and-reservation/🦀️.rs:11-21`). Its only caller found is the database command line.
- A stored archive is at most 80 MiB (`O/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:3`). Past it, edits are accepted and no longer stored (blocker `g1-m11-717`, written when the bound was 16 MiB).

## Who owns what

- XLSX ticket (`X`, open): stage `atomic-gesture` removes the 8,192 bound (keyed, growable applied log; `X/slice-atomic-gesture.md`, "document: no limit of 8,192 operations any more"). **Not compiled, not landed**; the live tree has the bound, and its stage folders were not found on this machine. Same ticket: `X/design-history-fold.md` and stage `feat-history-fold` (archive notice, then folding), not landed.
- Blockers: `g1-m11-717` (history grows without end). No blocker named the 8,192 bound; one is reported with this file.
- Claims: none on these files when read.

## Design

Event sourcing stays, no CRDT, and history is only cut behind a checkpoint that keeps what it cuts.

1. **Identities are bounded by the history since the last checkpoint fold, not by life.** The graph becomes the keyed growable log of `atomic-gesture`. Its size is paid from the history budget; there is no identity constant.
2. **One history budget in bytes**, the same number live, on disk and on the wire: the archive bytes since genesis. Fold when they pass half of the archive bound (40 MiB of 80); the kept tail aims at a quarter (20 MiB). Both are derived from `DOCUMENT_ARCHIVE_MAXIMUM_BYTES`, never repeated.
3. **Guaranteed undo: the newest 200 gestures of every author.** The budget never takes them. If they alone exceed it, nothing more folds and the person is told. (The XLSX design lets the kept count fall to 1; this has to be settled with its owner.)
4. **A fold is a checkpoint.** It writes, in this order: the cut (operation id), the new genesis snapshot and its digest, the set of folded ids, and the cut-off segment as a sealed read-only file beside the document. The live store switches only after all of it is stored. Nothing is deleted by folding. The split rules (no gesture or transaction split, no undo or redo across the cut, open conflicts, named lines and unconfirmed edits hold the cut) are those of the XLSX design.
5. **Visible.** The history panel shows bytes of the budget, step count and how far back undo goes; "Compact history" runs the fold with progress and Cancel. An automatic fold says so afterwards.
   - en "History compacted: undo reaches back to {time}. Older steps are kept in {file}." — de "Verlauf verdichtet: Rückgängig reicht bis {time}. Ältere Schritte liegen in {file}."
   - en "This document's history is full. This change was not made." — de "Der Verlauf dieses Dokuments ist voll. Diese Änderung wurde nicht vorgenommen."
6. **Late peers.** A newcomer takes the checkpoint pair and the tail (the hub already serves verified pairs, `🌎️hub/🛰️lag-rebootstrap`). Admission of a resent operation is by membership in the folded ids, never by clock. A peer older than the two newest folds rebootstraps, and its unsent edits are offered as new edits on the new genesis, with conflicts shown; long offline periods are not a goal.
7. **Hub documents fold only on a `Fold{through}` transition the hub orders**, after every attached copy confirmed the cut. The database engine keeps id and log offset, not the envelope.
8. **SQLite:** numbers inline and path segments packed (about 25 rows per path layer, roughly 40,000 layers), and the row bound derived from the file bound; over it, a refusal in both languages with the count, before any work.

## Stages

| Stage | What | State | Test, third party |
| --- | --- | --- | --- |
| H0 | refuse an edit, undo or redo before anything is recorded (`history.full`, EN/DE); save and export stay; warning `history.nearly-full` from 80 %; count what reopening counts; a sixteenth (512) stays free for undo, so edits stop near 7,680 one-operation steps | **prepared**: `🧱️plan-history-room.md`, batch 00 (in the check, not compiled) | store law with a configured limit of 32; neutral table; oracle twin open |
| H1 | land `atomic-gesture`; H0 is then removed | XLSX owner | its eight Python oracles |
| H2 | the archive notice of `feat-history-fold` step A | XLSX owner | its TypeScript laws |
| H3 | pure split with the 200-gesture guarantee and the sealed segment | open | 500 generated histories; content compared with a Python fold |
| H4 | verified switch for a single writer, the panel and the command | open | fast-check sequences |
| H5 | hub `Fold` transition, late peers | open | two replicas, all delivery orders |
| H6 | hub memory by offset | open | allocation count over 100,000 operations |
| H7 | SQLite packing and derived row bound | open | `bun:sqlite` reads the export |

Not written without a compiler: H1 to H7 change wire records, store switching and schemas. H0 covers the typed publication, apply, history verbs, the transaction lane, config and draft, composed groups, peers at the bound and a hub bound; what stays open is listed under "H0 gaps" in `🧱️plan-history-room.md`. The requirements and H1–H7 went to the XLSX ticket (`X/draw-history-requirements.md`).

## Acceptance

`🚶️walk-kit/acceptance.mjs`, row `nine-thousand-edits-of-one-document` (runs only when named: `zsh 🚶️walk-kit/accept.sh <origin> nine-thousand-edits-of-one-document`, budget 1 hour). It nudges one rectangle 9,000 times in batches of 250 (10 between 7,500 and 8,300), reads the applied count from the exported x, and reports the number at which it stops with the visible message. Because failure 1 leaves the edit on screen, a count alone would pass: a message or a logged capacity error also stops it. With a backbone attached it should stop near 8,190 today; with H0 near 7,680; with H1 it should pass. Syntax checked only. It does not reopen the document, so failure 4 has no journey.

## Not verified

- Every runtime statement above, in particular failure 1 (read along one call path).
- Whether a keyboard nudge is exactly one edit in the mounted editor.
- Memory per identity and time per edit on long histories.
