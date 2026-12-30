# ⏱️ What one small PDF edit costs live

Reading only; nothing built or run. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store`, `E` = `S/⚙️engine`, `B` = the PDF 1.7 `🧱️base`.
Measured by others: about 0.5 s per edit; Note 380 ms with a few blocks. Receipt 4.9 ms, item-wise retirement about 8 µs per item (`REPLAY.md`, `STEPS.md`). No phase of a live PDF edit is timed.

## 1. From accepted command to painted page: move one object

| # | Step | Where | Turns | Grows with |
| --- | --- | --- | --- | --- |
| 1 | command decoded and dispatched | `M/🔌️plugin/⚛️reactor/…/🛂️manifest` | few (not counted) | nothing |
| 2 | tool job: find the object, build the new page program, `SetPageContent::over` (two SHA-256 over the page's canonical JSON), `in_pieces` | `B/✏️editor/🖼️page/🖱️object-edits`; `B/🧬️schema/🧬️mutations/✏️set-page-content` | 1 or more | page |
| 3 | announce guard: `encode_op` of every operation | `📬️typed-operation-unit/🦀️.rs:515-525` | 1 | edit |
| 4 | preparation, per operation, in ONE turn: `diff` (digest again), `inverse` (digest), `apply_diff_cold` = clone of the whole snapshot | `S/📬️paged-one-item/❄️cold-apply/🦀️.rs:218-244` | 1 per operation | **document** (clone) and page |
| 5 | canonical digest of the edit, commit, cursor and revision | `E/🧳️bundle/🦀️.rs:375-500` | several | edit |
| 6 | the state before the edit goes to the tail undo cache; the one cached there before is queued for retirement | `E/🧳️bundle/🦀️.rs:484-488`; `E/🎞️live/…/📸️snapshot-reads-and-retained-replacements/🦀️.rs:249-273` | queued: items / items per turn | **document** (one item at a time) |
| 7 | announce: envelopes encoded and sent | `…/🛰️history-lane-commands-and-outbound:305-325` | 1 | edit |
| 8 | host asks for a save: the guest exports the whole archive (pack and history), the worker writes it | `…/🔸️open-document/🟦️.ts:50-55` | many | **document and history** |
| 9 | refresh: history cache, pending effects under a new snapshot read, views rebuilt | `M/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs:216-236` | several | page; panels may grow with pages (not traced) |
| 10 | host paints the canvas | renderer | 0 guest | page |

Not established: whether 6 and 8 finish before the paint. They share the single guest thread, so they delay whatever is queued behind them.

## 2. Who holds the previous state

| Holder | Where | Releases by |
| --- | --- | --- |
| tail undo cache (instant undo of the last edit) | `E/🎞️live/…:249-273`, filled at `E/🧳️bundle/🦀️.rs:484` | displaced-snapshot retirement |
| genesis (before the first edit, the current state is the genesis state) | `…:97` | a plain `drop` of the alias, never retired here |
| snapshot reads: tool jobs, renders, pending effects, save and export jobs | `…:61-89`; `…🖼️render-surface/🦀️.rs:142`; `…⌨️typed-command/🦀️.rs:329`; `…🚦️actions/🦀️.rs:746` | lease return (`S/🔗️read/🧾️return`) |
| host history cache the views borrow | `…🪟️projections/🦀️.rs:217,233` | replaced on refresh (not traced) |
| presence | no snapshot read found | - |

**Is "drop whole if last holder, else release" safe for PDF and note?** The split already exists: `ArcRootRetirement` takes `Arc::into_inner` (`🌱️value/♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs:141`), so a shared state only loses a count. What the flag changes is the last-holder branch: one `drop` instead of an item walk. For PDF 1.7, PDF 1.4 and note, Note's set states no owned type has an asserting `Drop` (its README, item 13; I did not repeat the scan). Two conditions to check before wiring it live, neither read to the end: (a) no retained-allocation ledger expects these bytes back through a receipt (replay declares it already, which suggests none does); (b) every last-holder path asks the same question, including the lease return, or a reader that outlives the store's alias still walks. A plain drop is one turn: for 100,000 items roughly 10 to 50 ms (estimate), which is a visible but single stall.

## 3. Best three changes (gain against risk)

1. **Drop a displaced state whole on the live path too** (the flag Note adds for replay, passed to `ArtifactStoreDisplacedSnapshotRetirement`). Gain: removes step 6. One page with 140 drawings, 1,000 to 2,500 items: 8 to 20 ms of walking, and at 64 items per turn 16 to 39 turns, 80 to 190 ms if the walk is turn-bound at 4.9 ms a receipt. 120 pages with 5,000 objects, about 100,000 items: about 0.8 s of walking alone per displaced state. Risk: low (one flag, one branch, PDF and note only). The turn-bound figure is the weakest link: the per-turn item grant on this ladder was not read.
2. **Save after the paint, and once per burst** (step 8): delay the export until the views are refreshed and the queue is idle for a short time. Gain: the export no longer competes with the next render; a burst of 10 edits writes once instead of up to 10 times. Size per export on the measured 200 KB page is 243 KB; its time is unmeasured, so the gain in ms is unknown. Risk: low to medium (TypeScript only; a tab closed inside the delay loses the last edit unless flushed on hide).
3. **Stop cloning what an edit does not touch** (step 4): put `objects`, `admitted_stream_roles`, `fonts` and `images` of `PdfSnapshot` behind shared owners (`Arc`, `make_mut` on write). Gain: clone and retirement (steps 4 and 6) then cost the edited page instead of the document: for the 5,000-object file about 100,000 cloned items become a few counts, and the 0.8 s walk in change 1 disappears even without the flag. Risk: high (every derive and wire form of the snapshot must produce the same bytes; `REPLAY.md`, "would Arc per page help"). Do it after 1 has been measured.

Not proposed: caching the page digest. It saves two to three SHA-256 passes over one page (a 200 KB page, about 0.6 MB of JSON each, a few ms each, estimate) at the price of an invalidation rule.

**To settle before building:** one timed edit in a small and in the 5,000-object file with turns per step (the wait notes and `typed-operation` traces give the step, not the time).
