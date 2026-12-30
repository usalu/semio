# 🔁️ What a PDF edit costs when a stored document is reopened

## Update after Note's measurement (supersedes "Expected result" and the clone row below)

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`.

- **Every operation walks the whole document.** `ColdMutationApplyFactory` (`P/📬️paged-one-item/❄️cold-apply/🦀️.rs:225-243`) clones the whole snapshot (`apply_diff_cold`, `📡️replication/🎮️mutation/🔺️diff/🦀️.rs:119`) and the replaced state is retired item by item. `PdfSnapshot` is all `Vec`, no `Arc`; stream bytes are copied unless shared, and only import shares them. 2 operations per edit.
- **Counts (estimated):** one page with 140 drawings, about 1 to 2.5 thousand items per operation; 120 pages with 5,000 objects, about 100 thousand, about 1.6 s per edit at 8 us.
- **A live edit takes the same path** (`ArtifactStoreOneItem`), so it walks the whole document too (inferred as the long file's slow edit).
- **Applying in place on the owned state, or a plain drop, removes clone and retirement** for `set-page-content`: `PdfDiff::apply` then changes only the edited page.
- **Stays in the PDF crate:** two whole-page digests per operation; the page program rebuild; and diffs with `graph_edit`, stream roles or objects, which still clone everything inside `PdfDiff::apply` (`🔺️diff/🧾️pdf-diff-aggregate/🦀️.rs:270-285`).

## Patch 6: linear page splice

`6-pdf-replay-in-place.patch`: `PdfIndexedDiff::apply_owned` removed and inserted one item at a time (items moved x removals and insertions); it now passes once. Small: one function, in `🔺️diff/🔀️tri-state-indexed-and-keyed`, with a law comparing 2,000 generated triples against the old algorithm. **Can go into round two if a gain only for large splices is worth it; a one-operator edit gains nothing measurable.** It assumes validated triples (unique places), which `PdfDiff::apply` checks first. Not compiled.

**Not done: one digest per page and operation.** `inverse` and `diff` are separate calls with only the base in hand. A memo would need the page compared or copied to be sound. Both digests stay.

`5-pdf-replay-law.patch` now also undoes all 1,000 edits back to the first page.

## After the release: would `Arc` per page help?

**Yes. My statement that it would not was wrong.** Retirement does not descend into a shared owner: it calls `Arc::into_inner`, and when others still hold it only the count is released.

- `🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs:28-29` (a shared lease quotes 0 cold bytes) and `:50-51` (stepped: `into_inner`, the payload is walked only if this was the last owner).
- Same rule in `📝️shared-utf8/🦀️.rs:17,65-66` and for shared `PagedBytes` (`📦️paged/🦀️.rs:153`).

So with the clone only raising counts, an edit copies one page (`Arc::make_mut`), and the replaced state releases one count for each unchanged page and walks the old page only.

What it takes (read, not designed):
- No `RetireOwned` for a plain `Arc<T>` was found; `ArcLease<T>` has it. A page wrapper needs that plus the derived traits (`ToValue`, `FromValue`, `CanonicalJsonTree`, `RetainedClone`, `NativeReceive`) with unchanged bytes.
- One lease per element still costs a step per element: fine for 120 pages, not for 5,000 objects. Share whole lanes (`objects`, `admitted_stream_roles`, `fonts`) or use a list with shared pages.
- `admitted_stream_roles` holds a second copy of page programs and must be shared too.
- It does not remove the digests, which stay proportional to the edited page.


Reading only; nothing compiled or run. Measurements are the coordinator's (old engine). `H` = `🏪️store/🧾️document/📜️history/💧️hydration`.

## The phases of Note's probe

`reload-profile.mjs` reads them from the page, and its own header says the decode/replay border is inferred: `admission` runs from the last 4 KiB command page until a load progress bar shows; `decode` while its completed count equals its total; `replay` from the first time it falls behind. So a jump between `admission` and `replay` can be where the bar started to lag, not a threshold in the guest.

## Per edit

Per edit: about 1.27 KB of history, 2 records (operations).

| Cost | Where | Times per edit | State |
| --- | --- | --- | --- |
| History decode, one `decoder.step` per pump | maintenance ladder, DecodeParent | 1,270 bytes / 87 per receipt = about 15 receipts, 70 ms | **inferred** from Note's figures; fixed by Note's set, item 7 |
| Hydration, one `step` per pump | ladder, HydrateParent | at least 1 prepare (`H/🚶️hydration-step/🔁️replay-and-targets:14-23`), 1 adopt inverse (`:65-73`), 1 adopt messages (`:77-99`), plus retirement and target steps | one edit per step **proved**; one step per pump **proved** by the hydrate-loop diff; fixed by that set |
| Operation decode | Pack value to `DslValue`, renormalised, to `PdfMutation` (`🚪️io/💾️binary/🧬️mutations`) | 2 | proved; Note decodes ordinal binary directly; cost not measured |
| `inverse()` then `diff()`, each a canonical JSON and SHA-256 of the whole page program | `set-page-content/🦀️.rs:145,156` | 2 x 2 digests | proved; grows with the page, not with the file |
| Snapshot clone by the cold fold | `🔁️replay/🧮️effective-operations-and-folds:248-253` | 2 | proved; streams are shared |

Total measured: 15.2 s of replay for 70 edits = 217 ms per edit, about 44 receipts at Note's 4.9 ms (**inferred**: receipts were not counted for PDF). Admission grows (8.3 - 5.3) s / 50 edits = 60 ms per edit, about 12 receipts, close to the decode estimate.

## Looked for and not found

- No snapshot kept per replayed edit: hydration builds `EditReplay::new_counted` (`:24`), whose record stride is `usize::MAX`.
- The mirror oracle that refolds short histories is `#[cfg(test)]` (`🛰️history-lane-commands-and-outbound:362`).
- Edit lookup is indexed. I found no fold restart and no scan over all earlier records per edit in the replay steps.
- What does grow with earlier edits: the page program, so digests and clones are quadratic over many edits on one page. At 140 edits this is small against the receipts (**inferred**, no timing).

## Already gone, and what remains

| Change | Effect on this |
| --- | --- |
| Wave 4 splices (live) | an operation stores runs, not the page; adds the two digests |
| Note's set, item 7, and `hydrate-loop` | both arms take many steps per loan, reading the clock every 4 steps: the receipt-bound share goes |
| Round two "announces in batches" | not analysed here |
| Remains | the compute per edit above; unmeasured |

## Expected result

With both loops the turns follow compute time, not steps. Note reopens 300 edits in about 4 s on its new guest, so 140 PDF edits under 5 s in all is **plausible, not proven**: PDF adds the value-tree decode and four page digests per edit. No PDF code patch: I found nothing I can show to remain after the two loops. `5-pdf-replay-law.patch` adds the law (1,000 small edits, replayed from stored operations, give the same page); it passes `git apply --check` and is not compiled. It covers the operation level, not the hydration path. No shared patch beyond Note's.

## To settle it

One reopen of the 140-edit file on the new engine with Note's probe. If it is still over 5 s, a CPU trace on a build with names tells digests, clones and decode apart.
