# 🧮️ The 8,192 bound: what a person meets, and the cures

24 December 2026. From code and `📚️long-history.md`; nothing was run or measured. The refusal stage H0 (lists `history-room`, `-gaps`, `-open`) is applied in the live tree.

## What counts
| Action | Steps |
|---|---|
| drag or nudge of any selection, also a group of 50 | 1 |
| brush or pencil stroke, new shape | 1 |
| typing in a text | 0; finishing it 1 |
| a command on n layers (fill, stroke, delete, paste, group, skew) | n + 1 |
| undo, redo, checkpoint | 1 each (undo frees nothing) |

- Steps are operations: ungrouping 1,000 shapes costs 1,002 to about 3,000 (`🧱️reader-limits.md`).
- Per document, for its whole life. A reload, duplicate, save and open all carry it.
- A held arrow key counts **every repeat** (confirmed: the shell's keydown dispatcher has no `event.repeat` guard).
- 512 are kept for undo and redo: **changes stop at about 7,680**; the warning starts at 6,144 (80 %).
- At the bound the document still opens, shows, saves and exports; every change is refused.
- EN "This document's history is full ({n} edits). This change was not made; saving and exporting still work." DE "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen). Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin."
- What they can do today: nothing proven. New Drawing and importing a JSON export should start at zero (not traced, loses undo, and an import is itself counted per layer).

## How fast (arithmetic, not observed use)
| Pace | Until refusal |
|---|---|
| one step every 4 s of work | about 8.5 hours |
| one step every 10 s | about 21 hours |
| 150 restyles of 50 shapes | full |
| a held arrow key at 30 repeats/s | about 4 minutes |

**Verdict: reachable by one busy person on one drawing within days. A release blocker for a real version.**

## Cures
| | What | Size | Effect | Stored format |
|---|---|---|---|---|
| A | raise `MUTATION_DAG_CAPACITY` (`…/📡️replication/🔗️causal/🦀️.rs:139`) from 8,192 to 65,024 (slot indices are `u16`) | the constant, the `history-room` table and laws that state 8,192, hub `max_document_operations` to be checked | about 8× the time. Cost: 11 bytes a slot (0.7 MiB a store) at birth; memory, reopen time and the linear `held_identities` scan at 65,000 are **unmeasured** | none; but it must be in the **first** release, or an older page cannot take a newer long document |
| B | "Start a fresh history": a new drawing from the current snapshot with an empty journal, the old one kept (aa3cf) | one store function, one library action, words; my estimate 4 to 6 files, not read through | a way out that loses no content; undo does not reach back, said in the dialog | none |
| C | fold the old history into the genesis (H1 to H7, XLSX ticket) | large, wire records and store switching, not landed | no bound | genesis and journal as now; breaks undo, checkpoints and names across the fold |

**Recommendation:** A and B before the first real version, C afterwards. A needs a measurement first: reopen time and memory of one document with 60,000 steps (walk row `nine-thousand-edits-of-one-document` raised to that count).

## C. Folding later without locking out old pages
**Answer: nothing has to be added to the stored format for the first release. One thing has to be proven in it: that a folded document opens.**

A fold writes a document of today's format: a new genesis (`parent_pack`: the state at the cut) and a journal (`parent_spr`) holding only the steps after the cut.

| Stored thing | What a fold does | First release needs |
|---|---|---|
| genesis pack | a filled snapshot instead of the empty drawing | any snapshot is accepted as genesis (by reading: yes) |
| journal edits after the cut | unchanged bytes; the first ones declare dependencies on operation ids that are no longer there | **a reader must not require them**: the fold (`fold_event_log`) and the runtime seed use ids only (by reading); remote ingest does check dependencies and matters only with a hub |
| transitions (undo, redo, checkpoint) | the cut is chosen so that no kept one names a folded edit | nothing |
| head record (`through`, `revision`, `position`, `snapshot`) | written anew for the shorter journal | nothing |
| edit numbering | continues, because the newest 200 steps of every author are always kept (the largest `sequence_number` survives) | nothing |
| "undo reaches back to …" | derived from the first kept edit | no new field. **Adding one later would make old pages refuse the file (`format.newer`)** |
| the folded steps | stay in the browser store's previous copy, or a separate file | nothing in the document |
| folded ids, for late peers | hub only | nothing |

Not folded, ever: a document with a second alternative, a checkpoint behind the cut, or open conflicts, until the XLSX design settles them.

**To put into the first release (test only, no product code unless it fails):** a golden "already folded" document: filled genesis, a journal of three edits whose first one depends on an id that does not exist. Law: it opens, shows the genesis plus three edits, undoes all three and no further, takes a new edit, saves and reopens. Store it beside the other golden files so that every later release reads it. This is the only guarantee; the rows above are from reading, not from running.
