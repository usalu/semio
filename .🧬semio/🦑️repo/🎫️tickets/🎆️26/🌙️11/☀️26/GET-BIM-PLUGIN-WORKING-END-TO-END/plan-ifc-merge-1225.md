# 🔀️ Plan: merge IFC into the open model (undoable), then linked models

Paths below are relative to `B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`, `IMP` = `B/🚪️io/📥️import/🏗️ifc/`, `EXP` = `B/🚪️io/📤️export/🏗️ifc/`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules/`. Read from the frozen copy `~/.frz/ccy`; line numbers are from there.

## Today
- **Export** derives, never stores: `global_id(key)` hashes (`EXP🧰️writer/🦀️.rs:139`); products use `product:{id}` (`:153`, independent of IFC class); everything else (types, site, building, generated parts, relations) uses `{CLASS}:{key}` (`:242`). `Tag`/`ObjectType` carries our id (`EXP🧾️context/🦀️.rs:134,190`). BCF relies on the same hash (`B/🚪️io/💬️bcf/🦀️.rs:119`).
- **Import never reads `GlobalId`.** Identity is `Tag`/`ObjectType` (`IMP📖️reader/🦀️.rs:377`), else a positional id: `sl-{step#}` (`IMP🏗️elements/🦀️.rs:64`), `st-{index}` (`IMP🏛️spatial/🦀️.rs:147`), types by name slug (`IMP🧬️data/🦀️.rs:164`). Foreign `Tag`s (often not unique) become ids, and `cold_insert` can overwrite (bug, fix in step 1).
- **Import replaces the document** through `Effect::LoadDocument`, outside undo, ≤ 64 MiB (`B/✏️editor/🎮️commands/📥️import-model/🦀️.rs:24,40`).
- Never exported: no GlobalId exists yet, but it is computable from the id. Foreign element without stable id: its GlobalId is lost on import, and re-export invents a different one.

## Design
**Exchange record** (persisted, shared, in the document; mutation `record-exchange`, chunked like underlay files, 98 304 B): per element `GlobalId → local id, kind, one digest per IFC-carried field`, written after every accepted merge only (see "Where the record lives"); the export states the recorded base's digest (`compare::base_digest`) in the IFC header. Export prefers a recorded GlobalId over the hash, so foreign identities survive.

**Where the record lives (decided 1225).** The store does have a persisted lane outside default undo (`ArtifactCommand::ApplyInLane`, `OS🏪️store/📬️command/🧬️schema/🦀️.rs:10-25,50-60`; undo skips it, `OS🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:194-200`). It cannot carry a shared record today: the lane tag is written into the local envelope only (`OS🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs:163-165`; no lane in the replicated edit), batch publication admits only `Document` (`OS🏪️store/📬️paged-one-item/🦀️.rs:206,217`) and an artifact command cannot name a lane (`OS🔌️plugin/📜️declaration/📨️emission/🦀️.rs:59-74`). So: **record only on an accepted merge**, inside its undo step (undo removes record and changes together), and put the base digest into the exported header. Export writes no history. Consequence: between an export and the first accepted merge there is no stored base, so that merge follows "No record". If that is not acceptable, the next option is per-element base digests written into the IFC file itself; it needs no history write.

**Matching:** recorded GlobalId → hash of each current id (and type key) → otherwise new, id `ifc-{GlobalId}`. Never by `Tag` or name (copies in other tools keep the `Tag`). Materials have no GlobalId: exact name, else new. Generated parts and relations are derived, not matched.

**Three-way, per field, in projected space** `P(x) = import(export(x))`, so lossy export does not look like an edit. `O`=P(ours), `T`=theirs, `B`=recorded digest. Only fields where `T≠B` are written onto our record; fields IFC does not carry are never touched.

| Case | Result (default) |
|---|---|
| only theirs changed | update |
| only ours changed, or both equal | keep |
| both changed, different | **conflict** (keep mine) |
| in theirs, not in base or model | add |
| in base, not in theirs, unchanged here | delete |
| in base, not in theirs, edited here | conflict (keep) |
| deleted here, changed by them | conflict (stay deleted) |
| in model, never in base (local, never exported) | keep, never delete |
| element the reader skips (unsupported) but GlobalId present | keep, listed as "not read", never delete |

**No record** (first merge of a foreign file): adds and differences only; every difference is a conflict; nothing is deleted.

**Dependencies:** order = materials → types → site/building → storeys/grids → hosts → openings and hosted → other elements → properties/classifications/groups → deletions. Rejecting an add rejects its dependents. A referenced, locally deleted type/storey/host is a conflict on the dependent. A host deletion whose cascade would take local-only work is a conflict.

**One undo step:** one command emits one `Emit` (`artifact_mutations`, transaction-stamped). Limits found:
- 65 536 rows incl. inverses (`OS🏪️store/🎮️one-item/🦀️.rs:14,92`); edit ≤ 64 MiB − 64 KiB, one op ≤ 252 KiB (`:21,23`).
- 8 192 envelopes per sync batch (`🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:153`); DAG capacity 8 192 (`…/📡️replication/🔗️causal/🦀️.rs:139,589`; drained `applied` ids appear to still count).
- Delete cascade inverse ≤ 8 191 rows (`B/🧬️schema/🧬️mutations/🌊️cascade/🦀️.rs:221`).

Over the measured limit the preview says so and disables Accept. It never splits silently. Raising the limit is framework work (step 0 decides).

**Preview / progress / cancel:** staged job modelled on `📤️export-model` (progress `:387`, cancel `:408`): read → parse (`pace`, stride 64) → match → compare → plan. The plan is ephemeral local-only; the panel shows counts (add, update, delete, conflict, unchanged, not read) per category, rows with old/new, and per-row and bulk choices. Accept recomputes if the document revision moved. Cancel writes nothing. Commit is atomic. All strings EN and DE.

## Steps (each test first; vectors are `🔣️.json`; oracle = IfcOpenShell / `ifcdiff`)
Effort: S ≈ 1, M ≈ 2–3, L ≈ 4–6 agent runs; a run generates for roughly 10–20 min, plus build and test waits (not estimated).

| # | Work and files | Test / oracle | Effort |
|---|---|---|---|
| 0 | Law written, **not run**: `OS🏪️store/🧪️tests/🧪️large-gesture` (1000, 8000, 8192, 8193, 20000 operations; ingests events one by one, not as one 8 192 batch) | run it; the first failing size is the cap | S–M |
| 1 | Reader returns `GlobalId` per element; positional and duplicate-`Tag` ids become `ifc-{GlobalId}` (`IMP📖️reader`, `IMP🦀️.rs`, per-module fallbacks) | duplicate-Tag and Tag-less fixtures; ifcopenshell GlobalId list | M |
| 2 | `record-exchange` mutation, snapshot/diff schema (`B/🧬️schema`), export lookup (`EXP🧰️writer`, BCF), header digest; written by the accepted merge, not by `📤️export-model` | export → record = file's GlobalIds per ifcopenshell; foreign round trip keeps GlobalIds | L |
| 3 | **Written** (crate `IMP🔀️merge`, `🧾️projection`, `👣️fingerprint`): projection, field digests, record-versus-geometry check | `P(P(x)) = P(x)` and export-twice gives no change on every fixture; `ifcdiff` empty | L (finds round-trip bugs) |
| 4 | **Written** (`IMP🔀️merge/⚖️compare`): matching and three-way classifier, pure | table above as vectors; change sets vs `ifcdiff` | M |
| 5 | Planner: records → ordered mutations for all IFC-carried kinds (`IMP🔀️merge/🧾️plan`); add missing `set-*` leaves | apply(plan) then export = theirs where accepted (ifcdiff); undo = original; cycles/dependency vectors | L×2 |
| 6 | Command `B/✏️editor/🎮️commands/🔀️merge-model`, job, progress, cancel | cancel at every stage leaves doc unchanged; stale-preview case | M |
| 7 | Panel `B/✏️editor/📌️panels/🔀️merge`, EN/DE, keyboard and screen reader | UI tree snapshots, locale completeness, one end-to-end in the app | M |
| 8 | **Linked read-only:** `create/set/delete-link` (name, blob reference, placement, visible); derived snapshot cached by file digest; rendered and snappable, not editable, ids namespaced; reload = replace file (`B/🧬️schema/🧬️mutations`, viewport, browser panel) | edits on linked ids refused; own export excludes links (ifcopenshell count); undo of link add/reload | L |

## Open risks
1. Step 0 may show a ceiling near 8 192, possibly for a whole session, which large merges exceed.
2. **Handled in step 3:** theirs never trusts an authoring record alone. Where our export of the record reading does not state what the file states, the element is read again without the record; geometry-derived fields that differ are taken, the rest stays `outside` and is a conflict. `P` stability is a law in the merge tests (not run yet).
3. Local ids can be reused after delete (`{prefix}-{ordinal}`, `B/✏️editor/🧰️kit/🦀️.rs:136`), so the hash can match a different element; a recorded kind/digest mismatch must downgrade to conflict.
4. **Decided:** see "Where the record lives"; export adds nothing to history.
5. Two users exporting or merging concurrently: the record is last-writer per GlobalId; an older file is compared against a newer base. Keeping the export's digest id in the IFC header would let the merge pick the right base.
6. `GlobalId` characters (`$`, `_`) must be legal in local ids.
7. **No file chunks in history for links.** The framework has a content-addressed blob store (`BlobStore`, `OS🏪️store/🧩️composition/👥️space-member/📥️lifted/🏪️store/🔗️member-link-resolution-and-blob-store/🦀️.rs:162-167`; `FileBlobStore`, `OS🏃️run/📡️channel-ports/🦀️.rs:60`; plugin `blob-write`/`blob-load`, `OS🔌️plugin/🌐host/🫙️blob-port/🦀️.rs:1-6`). Step 8 stays: a link stores the blob reference only. Check first that blobs reach other users through the hub.
