# Design: an instance does not decode the document it just imported

## Today (by reading)
`openPickedFileV1` creates the new app, then dispatches the import into it. The importer decodes the file to a snapshot `S`; `document_load_emit(&S)` encodes `S` to a pack and drops `S`; the shell hands the pack back to the same instance as `LoadDocumentArchive`, which decodes the pack into a second `S`.

## Change
The instance keeps `S` until the load of exactly those bytes arrives.

1. **Hold.** `document_load_emit` takes the snapshot by value. The emission carries it beside `Effect::LoadDocument` as `HeldDocument { snapshot: Arc<S> (type erased), digest: blake of the pack, length }`. It never crosses the component boundary.
2. **Keep.** Publication of the effect (`📬️typed-operation-unit`, where the load effect is stamped) moves the hold into one slot of the instance, computing digest and length over the pack as it leaves (after the identity stamp).
3. **Take.** `HydrateParent` (`🪜️maintenance-ladder`): if the received parent pack has the held digest and length, it builds the hydration with the existing `RetainedPersistedDocumentHydration::from_admitted_genesis(AdmittedArtifactGenesis::admitted(S, digest), history, ..)`, which starts at `Phase::Begin`. `S` is moved, never cloned. Otherwise it decodes the received bytes as today. The received pack bytes are dropped either way.
4. **Release.** The slot is emptied when the load takes it, when a load with other bytes arrives, when the document load is refused or cancelled, when another import replaces it, and on instance close. Release retires `S` through the app's snapshot retirement factory in budgeted turns, like a replaced document; never a plain drop of a large snapshot.

No WIT change, no channel change, no shell change, same for every plugin. A folder or archive load that was not preceded by an import finds the slot empty.

## Files
- `🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts` (emit by value)
- `🔌️plugin/📜️declaration/🪟️surface` and the other callers of `document_load_emit`
- `🔌️plugin/📜️declaration/📨️emission` (the emission carries the hold)
- `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit` (keep)
- `🔌️plugin/🧵️instance/🏪️stores` (slot and its retirement, close)
- `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder` (take)
- the two reference/genesis emit helpers stay on the decode path

## Laws (performance and unit, fixture driven)
- an import followed by its load decodes the pack zero times (count of pack decodes);
- a load whose bytes differ decodes the received bytes and shows their document;
- cancel, refusal, close and a second import free the held snapshot (live heap returns);
- memory law, phase import to load: never two snapshots live.

## Open for review
- Is the identity stamp part of the pack bytes the digest covers, and is a held `S` still equal to what decoding the stamped pack yields?
- May `from_admitted_genesis` be used under the load's operation and generation, with the history decoded from `parent_spr`?
- Budget: which retirement demand funds releasing the held snapshot?

## Binding conditions after review (a29f6806373453bf7 and the coordinator); they replace points 3 and 4 above where they differ
- The received pack is kept (later saves write it). Take with `RetainedPersistedDocumentHydration::from_verified_pack(Some(S), received_pack, parent.digest(), ..)`, after the pages are hashed and before a receiver is born, for replacement loads only (never `MergeParent`), with the size refusals of the decode path.
- Opt-in per codec, with a law that held equals decoded (XLSX: snapshot, source parts, named strings, lines and canonical bytes over the whole fixture corpus).
- Fill the slot only when the outbox accepted the effect; `keep_load_effects` and `keep_polled_load_effects` retire the hold; hold `S` itself, not an `Arc`.
- Release through maintenance and close steps with the snapshot retirement demands: on mismatch before a receiver is born, on refusal, and on any other published edit or load.
- Implementation starts in features-large after the next freeze is announced.
