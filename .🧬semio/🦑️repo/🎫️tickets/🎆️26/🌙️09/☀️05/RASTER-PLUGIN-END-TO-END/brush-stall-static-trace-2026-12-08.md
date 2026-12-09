# Brush stroke stall: static trace (2026-12-08)

Paths relative to `🧰️framework/` unless noted. `STORE` = `🛍️products/💻️os/🔨️modules/🏪️store`.
Static reading only, no build. Confidence: high on the mechanism, medium that the durable-group lane is the active one (confirm with the probe below).

## Verdict

The stall is not a deadlock and not a funding bug. It is slow progress: the publication of the painted image costs about one retained item per byte of canonical JSON text, twice, and one turn pays about 57 items, so the 32768-turn cap is reached long before the image is published. "phase items 7" is only the leftover of a 64-item turn after earlier pump iterations spent 57 items on that work.

## 1. Why phase items = 7 and where the message comes from

- Emitted at `STORE/../🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs:273-280` (`publish_mounted_typed_operation_pump`). Gate `publication_turn_funds_step` at `:22-24`: `phase_items > scope_items`.
- `scope_items` = `original_receiving_scope_headroom().0` = 10 (`🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`, `2 + 2*(copied_items 2 + 2)`), independent of payload size. The sibling check at `📬️typed-operation-unit/🦀️.rs:176-182` subtracts the same 10 from the phase items.
- The cost of a receiving step does NOT scale with payload item count. It is a constant 10 headroom.
- `phase_items = cx.retained_grant().maximum_items`. The fixture renews to the preparation grant (64) before every `advance_typed_operation_publication` (`🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs:352-361`, `fixture_renew_turn` -> `testkit::renew_turn`, `renew_local_turn` sets `retained = current + grant`). So each turn starts with 64.
- The pump loop (`mounted-run-and-pump:244-290`) runs publication units back to back until the turn has 10 or fewer items, then logs the wait and hands the turn back. 64 - 57 = 7, matching the log; 2,005,250 items / 32,768 turns = 61.2 per turn, matching "every turn is spent fully". The operation is therefore making real (item-sized) progress every turn, which is why the fixture's idle guard (`after==before`) never fires.
- The wait text is the LAST unit's exit reason, not the cause. The cause is what spent the 57 items first.

## 2. What spends the items: one item per output byte of canonical JSON (primary suspect)

`STORE/🧩️composition/🗄️durable-group/🧵️planning/🦀️.rs:56-80`, `DurableCanonicalOutputV1::advance`:
- Phase 1 "measure" and phase 3 "write" both run the canonical JSON cursor with `let mut byte = [0];` (`:65`) and `encode_chunk_admitted(source, &mut byte, child)` (`:66`). A one-byte output buffer. Every call returns `copied_items: 1` (`:58`, and `step.ownership.progress()`), with `copied_bytes` about 27 per call (cursor demand + `size_of::<usize>()` + `size_of::<DurableJsonBudgetV1>()`). 55.57 MB / 2.005 M items = 27.7 B per item, which matches this overhead and cannot match a bulk octet leaf.
- So items = 2 x (JSON text bytes of the durable group). Measure pass plus write pass.
- The cursor's own multi-byte fast paths are disabled by the 1-byte buffer: `STORE/🧵️canonical-edit/🦀️.rs:386` (octet-array batch needs `output.len() >= 4`), `:405-415` (contiguous text run of up to 64 bytes needs `output.len()` > 1).
- The same one-byte pattern exists in the wire encoder when hex is on: `STORE/🧵️operation-wire/🦀️.rs:211-212` (`original_byte = [0]`). Check this one too if the probe says the stalled lane is the operation wire, not the durable group.

Size arithmetic. A 512x512 RGBA frame is 1,048,576 bytes. As the canonical JSON array of numbers (`ArtifactCanonicalOctets` -> `Node::Array`, `🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs:205-218`) that is about 3.5 MB of text per pass, 7 M items for both passes, 123k turns at 57 items. Even base64 (1.4 MB per pass) at one byte per item is 2.8 M items, 49k turns, still over 32768. So fixing only the text form is not enough.

## 3. Which raster values are still item-wise

Checked, with evidence:
- `SemioImageFrame.rgba8` and `SemioImageSnapshot.icc` (`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🧬️schema/📸️snapshot/🦀️.rs:48-53, 90-96`) now carry `#[value(with = "semio_framework_value::bytes", ...)]`. That role is honoured by `ToValue/FromValue` and by the canonical derive (`🔨️modules/🌱️value/✨️derive/🧵️canonical/🦀️.rs:47,113` wraps in `ArtifactCanonicalOctets`) and by the operation-wire pack-value receiver (`STORE/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs:34`, `canonical_tree_octets()` -> one `IntrinsicBytes` view).
- That role is NOT honoured by the other canonical-JSON walkers. Only pack-value and the PDF borrowed encoder read `canonical_tree_octets`. The store's canonical encoder (`STORE/🧵️canonical-edit/🦀️.rs`, `canonical_json_node` -> `Node::Array(len)` then per-child `U64` nodes), the digest (`STORE/📒️ledger/🔏️digest`, `🔏️borrowed-digest`) and the durable planner still walk or print one node per byte.
- `RetainedClone` of `Vec<u8>` is NOT the problem: `u8` has `native_copy()` (`🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🔢️scalar/🦀️.rs:92-100`), and `VecCursor` clones in bulk pages up to 64 KiB for one item (`🧬️contract/📚️vec-cursor/🦀️.rs:50,76`; `⚙️engine/📋️copy/🦀️.rs:31` returns `copied_items:1`). This contradicts the "clone counts per sample" suspicion.
- Raster own types: `RasterImageAsset.data`, `WritePixelRegion.samples` (`✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔲write-pixel-region/🦀️.rs:24`) and `RasterPixelRegion.samples` (`🔺️diff/🧱️delta-model/🦀️.rs:26`) declare `with = "semio_framework_value::bytes"`, but they derive only `ToValue/FromValue`, not `CanonicalJsonTree/RetainedClone/NativeReceive`. They do not themselves walk per byte; the host value they travel in is converted by `to_value` into `DslValue::Bytes` (single leaf). No `Vec<u32>` or `list of uint` pixel field remains in raster `*.rs`. I did not find a remaining raster pixel field outside these.
- Stale schema JSON: image record-spec was reported updated to `bytes64` by the migration agent (`raster-octet-migration-remainder-2026-12-08.md`). Not re-verified here.
- The `paintStroke` mutation itself carries only `points` and `selection` runs (`🧬️schema/🧬️mutations/🖌️paint-stroke/🧬️schema/🔣️.json`). The stroke's pixels are NOT in the mutation. "Every application rasterizes it afresh on its base and files the painted image as a new content-addressed asset". The 1 M-byte painted frame is therefore the new asset child (`RasterAssetChild = ArtifactChild<SemioImageSnapshot>`, `🧬️schema/🖼️asset-content-and-patch/🦀️.rs:18`). Its durable publication is what burns the items. Selection runs and points are small.

## 4. Recommended fix (in order)

1. Make the durable planner emit multi-byte chunks. In `DurableCanonicalOutputV1::advance` replace `let mut byte=[0]` by a stack buffer (for example `[0u8; 64]`) sized from `min(64, grant copy headroom)`, loop `self.budget.advance_byte` over `written_bytes`, push the slice in phase 3, and charge `copied_bytes` per byte written (it already adds `step.written_bytes`). Add the fixed per-call overhead once per call, not per byte. Keep `next_demand` consistent (`next_encode_output_bound()` becomes the buffer length). This alone cuts items 20x to 64x.
2. Make the canonical writer emit octets as base64 text with a native text cursor (the plan in `canonical-octets-base64-plan-2026-12-08.md`, no code applied). The text cursor then runs the contiguous/64-byte fast path (`canonical-edit/🦀️.rs:405-415`) and the JSON shrinks from 3.5 MB to 1.4 MB.
3. After 1 and 2: about 1.4 MB / 64 B x 2 passes = 44k items = under 1k turns. The same two changes need the matching `operation-wire` hex path (`:211-212`) if that lane also carries the image.
4. Add a test beside `canonical-edit/🧪️tests/🔬️octets`: a one-megabyte octet field planned through `DurableCanonicalOutputV1` under a 64-item grant must finish in under N turns (a few hundred), and its JSON must equal serde's output (second-implementation check as CLAUDE.md requires).

Not a fix: raising `maximum_items` in the fixture or lowering the receiving scope headroom (10). That hides the cost; real hosts grant 64 per turn too (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, `🏇️mounted-owner/🦀️.rs:54-57`).

## 5. How to confirm in one run (for the probe agent)

In `DurableCanonicalOutputV1::advance` log `phase()`, `length` and `cursor` progress once per 4096 calls; or in the pump log `before/after` `cx.retained_progress()` of the first unit per turn plus `mounted.pending_artifact_publication.lane()`. Expected: lane = Artifact (durable), phase = "measure"/"write", `length` growing by about 57 per turn and reaching a few million. If instead `length` is small, the active lane is the operation wire hex path (section 2, last bullet) or the store receiving walk; re-trace there.

---

# Addendum (coordinator follow-up): the durable planner is ruled out, where do the items come from?

Static only. Paths as above; `HARNESS` = `🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs`.

## A. Retraction

Section 2 above (durable planner, one byte per item) is wrong as the cause: run 56 with a multi-byte buffer gave identical counters. Treat section 2 as a separate inefficiency only.

## B. Is 2,005,250 a flat pre-stall total? Probably not flat, but it IS data-independent

- The harness refuses on `idle >= maximum_idle` (`HARNESS:431-433`) with `maximumIdleTurns = 4096` (`🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json:11`), and returns `complete=false` on `turns >= maximum_turns` (`HARNESS:340`, `maximumTurns = 32768`, same fixture line 8). Both end in the same `typed_operation_settlement_refusal` text (`HARNESS:445-451`).
- The reported count is exactly 32768 = `maximumTurns`. A loop that stopped making progress at turn T would have been refused at T+4096 (idle), so it would report a smaller number unless T = 28672. The progress test is `after == before` where `before/after = (cx.retained_progress(), receipt vector lengths)` (`HARNESS:344, 428`). So in every 4096-turn window something in (retained progress, receipt lengths) changed. It is therefore NOT a flat counter, unless the change came from the receipt lengths and not from the retained counters (see suspect 3).
- Per-turn averages over 32768 turns: items 61.2, copy bytes 1,696, capacity 131.5, release 90.4. Identical totals in runs 51 and 56 after a planner change means the total is `turns x constant`, not `payload size x constant`. That points at a fixed per-turn charge, not at the size of the image.
- The ceiling in the message (16,777,216 items) is the fixture's own total, so 2 M of it is not a cap hit.

## C. Where phase items = 7 comes from (revised)

Per turn the harness renews to 64 items before the pump (`HARNESS:362`, `fixture_renew_turn(cx, fuel, fresh_grant.restricted_by(mounted_policy.preparation))`, `testkit/🦀️.rs:56-66` `renew_local_turn`). The real host additionally holds a floor back for the continuation (`reserve_turn_floor`, `🔨️modules/🧵️job/⏱️context/🦀️.rs:584-589`, called at `⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs:28`); the fixture does not. So the 57 items are spent between that renew and the check in `publish_mounted_typed_operation_pump`, by units that count (every item charged via `StepContext::consume_retained`): that is the only phase in the loop that can spend about 61 items per turn. 61.2 per turn is about the 64 grant minus the 7 left, plus about 4 spent by `revalidate_mounted_publication` and `follow_derivable_children` after the pump. A maintenance step before it cannot explain it, because the harness renews again after maintenance (`HARNESS:359`).

The pump's own docstring (`mounted-run-and-pump:242`) says its grant is "64 one-item units batched within the turn". Each unit is one ladder step ("prepare one item, fold it, retire its preparation owner ...", docstring at `:162-170`). 27.7 copy bytes per item is the size of one such step's receipt (`moved(bytes)` style `copied_items:1` receipts, for example `RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,...}` at `STORE/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs:52`), not the size of the data moved.

## D. Ranked suspects

1. **The typed mutation or asset is received element by element through the native JSON receiver (`OriginalJsonReceiving`, `JsonInputPolicy::Canonical`).**
   - `STORE/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs:38-55` and `:70`: `with_original_receiving` parses the canonical JSON op text back into the typed `M: NativeReceive<DslValue>`.
   - The canonical writer still emits octets as a JSON array of numbers (`🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs:205-218`; the coordinator's own finding in `raster-octet-migration-remainder-2026-12-08.md`).
   - The derive deliberately makes `Vec<u8>` octet fields use the generic sequence receiver: `🌱️value/✨️derive/⚙️expansion/🦀️.rs:283-286` ("a plain `u8` sequence on every native original wire"), `🛬️receive/🦀️.rs:41` (octet fields are accepted without a custom port), and `Vec<T>` uses `NativeSequenceReceiver` (`🌱️value/🛬️decode/🧳️owned/🌳️value/🦀️.rs:268`), which appends one element per receive step.
   - So a 1 M-byte `samples`/`rgba8` field costs at least one receive step per byte (number token) plus one fold, about 2.1 M items, which matches 2,005,250 near the cap (2 x 1,048,576 = 2,097,152). 55.6 MB / 2.0 M = 27.7 B per step is the receive-step receipt. This is independent of how the writer, the planner or the retained clone batch, which is why run 56 did not move.
   - Which M: the one the stroke publishes through `with_original_receiving` or `with_original_wire_value_receiving` (`:119-123`, `pack_value::source::<M,false>`). The octet role is honoured only in `pack-value.rs:34` (`canonical_tree_octets()` returns one `IntrinsicBytes` view) for the Pack Value comparison projection, not in the JSON receiver.
   - Fix direction: give octet fields a bulk native receiving port (`DslValue::Bytes` / base64 string -> `Vec<u8>` in one funded page step, paged like `PagedBytesCursor` at `🌱️value/🧬️retained-clone/📦️paged/🦀️.rs:24`), and make `OriginalJsonReceiving` take the base64 text form (the writer change from `canonical-octets-base64-plan-2026-12-08.md`). Until then `native_octets()` in `✨️derive/⚙️expansion/🦀️.rs:284` is the line that sends them down the per-element path.
   - Counter-test that decides it: in a unit test, receive a one-megabyte `Vec<u8>` octet field with `#[value(with="semio_framework_value::bytes")]` through `OriginalJsonReceiving` under a 64-item grant and print `copied_items`. If it is about 2 M (or 1 M), this is the cause.

2. **Native sequence element storage (`NativeSequenceCollection<u8>`) with no bulk page path.**
   - `🌱️value/🛬️decode/🧳️owned/📦️storage/🌱️seed/🦀️.rs:4-31` has a `SeedKind::Bytes` path only for byte-copyable element seeds with 1 KiB parts (`part_count`, `:23`), and the prefix storage (`📦️storage/📋️prefix`) is an array-prefix helper. If `u8` is not routed to it, each element costs one part. Check whether `u8`'s `NativeReceive` has a `receiver_template` (`🌳️value/🦀️.rs:268` offers one only `!subset`). The record-subset receivers used for typed records (`record_subset_receiver`, as in `RasterImagePayload` at `🖨️raster/.../🧬️schema/🖼️image-payload/🦀️.rs:~95`) return `None` for templates (`subset` true) and fall to the slow path. This is the second place to confirm for suspect 1.

3. **A per-turn maintenance step that always reports progress and keeps the idle guard from firing.**
   - `HARNESS:345-361`: `!app.maintenance_terminal_is_empty()` is true at the end of the run (`maintenance empty false` in the message) while its demand is zero. `mounted_owner_maintenance_step` (`🧵️instance/🔌️plugin-app-impl/🦀️.rs:144-158`) maps `Complete` with a non-empty terminal to `Progress`, and the harness pushes a receipt when `maintenance.progress() != default` (`HARNESS:356-357`), which grows `receipt.ownership_receipts`, so `after != before` and `idle` resets forever. That explains how the loop can reach exactly 32768 turns without the 4096 idle guard firing even if the pump itself stalls.
   - It does not explain the 57 items (the harness renews after maintenance, `:359`), so treat it as the "why no idle refusal" cause, not the item burner.

4. **Not the raster image clone.** `Vec<u8>` retained clone is bulk: `RETAINED_CLONE_BULK_PAGE_ITEMS = 1024` / `RETAINED_CLONE_BULK_PAGE_BYTES = 64 KiB` (`🌱️value/🧬️retained-clone/🧬️contract/🦀️.rs:32`, `🎟️control/🧬️contract/📏️physical/🦀️.rs:4`); `extend_into` returns `copied_items:1` per page (`⚙️engine/📋️copy/🦀️.rs:31`). `RasterImagePayload` is an `Arc` alias costing one item (`🧬️schema/🖼️image-payload/🦀️.rs:~96-125`).

## E. One probe that settles it without a rebuild loop

In `OriginalJsonReceiving::advance` (the `ArtifactOriginalOperationReceiving` impl at `STORE/.../🧳️receiving/🦀️.rs:~28`) log `std::any::type_name::<M>()` and the cumulative `copied_items` of its returned steps every 16384 calls. If it is the receiver, the log shows one `M` (the raster mutation or image asset) climbing into the millions; if instead the counts come from a different `advance` (pump unit), print `mounted.pending_artifact_publication.as_ref().map(|p| p.lane())` and the `TYPED_OPERATION_PUBLICATION_PUMPS` unit kind per turn from `record_typed_operation_unit` (`🔁️stall-witness-and-unit-advance/🦀️.rs:98-105` shows the kinds: Worker, Retirement, LatestWins, Idle, plus Publishing).

---

# Addendum 2: the seal's canonical tree cursor visits the octet leaf one element per call (found statically)

`FW` = `🧰️framework/🔨️modules`. `STORE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. Line numbers are of the current files.

## Which traversals touch the pixels

- Semantic (`ArtifactCanonicalEditAuthorityCursor`, `FW/📡️replication/🎮️mutation/🧵️canonical/🛂️authority/🦀️.rs:54-90`) compares only actor, line, id and the scalar sequence/clock fields. It never visits the payload. Not the cause.
- Identity (`.../🪪️identity/🦀️.rs:41`) appends only the actor and id texts. Not the cause.
- Hash (`ArtifactCanonicalEditSealCursor`, `FW/📡️replication/🚪️io/📝️text/🧵️canonical/🔏️seal/🦀️.rs`) is the one. It drives `ArtifactCanonicalJsonTreeCursor` over the WHOLE edit (including the 1 MiB `rgba8`) TWICE: `Phase::Count` (length pass) then `Phase::Hash` (framed hash pass), see `:25-27` `enum Phase{CountStart,Count,Header,HashStart,Hash,...}`, `:134-162` (`phase==Phase::Count` branches).

## Mechanism (three links, all quote-driven)

1. **The driver grants exactly the quote.** `NativeDecodeControl::with_allocated_effect_reported` builds the effect grant as `RetainedCloneGrant{maximum_items:1, maximum_copy_bytes:demand.copy_bytes, ..., maximum_depth:demand.depth}` (`FW/🌱️value/🛬️decode/🛂️allocation/🦀️.rs:22-23`). `ArtifactStoreCanonicalSource::advance_original` runs inside it (`STORE/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs:339-346`, `demand=self.preparation_demands()` at `:314-317` = `owner.next_demand()`), and the sealer is called with `child(g)` (`STORE/🧵️canonical-edit/🧳️source/🦀️.rs:~137`, `child` at `:31`, items forced to 1). The work quote is the seal's `next_work_demand` (256, `seal:96-107`).
2. **The tree cursor quotes only one byte for an array element.** `ArtifactCanonicalJsonTreeCursor::next_demand` (`FW/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs:~668-680`): `copy_bytes = match frame.phase { Inspect => scalar.bytes.len(), ObjectNext if ... => 0, _ => 1 }`, or `retained_alias_demand(...)` when `child_pending`. So during the u8 array the effect's copy grant is 1 byte (comma) or one alias demand (element), never a window.
3. **The batching paths are gated on a window the quote never provides.**
   - `flat_run` (`🧭️tree/🦀️.rs:394-400`) returns `None` unless `window = min(output.len(), grant.maximum_copy_bytes, 1024, work*64) >= FLAT_MINIMUM_BYTES (32)` (`:342`). `grant.maximum_copy_bytes` is the 1-byte or alias quote, so it is always below 32.
   - The only path that survives is the single-element fast path (`:~684-698`): `if !pretty && child_pending && ArrayChild|ArrayNext && output.len()>=3 && Node::U64(0..=255)`, which writes ONE number and returns `copied_items:1, copied_bytes: copied+bytes, written_bytes: bytes`. For 0..=255 that is `2 x digits` = 2 to 6 copy bytes plus framing, i.e. the 3 to 7 bytes per call you measured. The comma costs a separate 1-byte, 1-item call (phase `ArrayNext`, quote `_ => 1`).
   - The seal then cannot chain: its inner loop `for _ in 0..SEAL_TURN_BYTES` breaks on `effect.actual().is_some()` (`seal:~166, ~196`) and `advance_window` only runs when `chains(window)` i.e. `window > 256` (`:104`), which requires a wide grant.
   - Result: about two tree calls per byte (element + comma), each charged `copied_items:1`; 1,048,576 bytes x 2 calls x 2 passes (count + hash) = 4.2 M calls. At 57 items per turn and a 32768-turn cap you reach about 2.0 M (your total) and stop. The "completed-item counter rises by exactly 1 per call" is the seal's `progress=RetainedCloneProgress{copied_items:1,..}` (`seal:146`).

The octet role never reaches this cursor: `ArtifactCanonicalOctets::canonical_tree_child` exposes each byte as a `u8` node (`🧭️tree/🦀️.rs:205-218`), `canonical_tree_octets()` / `canonical_tree_octet_source()` have NO reader in the tree cursor, the seal, the canonical-edit encoder or the digest (only `pack-value.rs:34` and the PDF encoder read them).

## Fix (octet leaves as one bulk run, one item per chunk), in order

1. **Quote a window for array frames.** In `ArtifactCanonicalJsonTreeCursor::next_demand` (`🧭️tree/🦀️.rs`, the `copy_bytes` match at about `:668`), for `!self.pretty` and `Phase::ArrayNext | Phase::ArrayChild` with `frame.ordinal < frame.length`, quote `copy_bytes = FLAT_WINDOW` (a constant of 256, at most `FLAT_MAXIMUM_BYTES`) instead of 1, and keep `child_pending` alias demand added on top. Then the driver grants a window (`with_allocated_effect_reported`, `:23`), `flat_run` passes its `window >= 32` gate and batches up to 1024 bytes per call (about 300 elements per item). Also quote the matching work (`next_work_demand` of the seal at `seal:96-107` already returns 256, enough for `flat_run`'s `work*64 = 16 KiB`). This alone cuts 4.2 M items to about 15 k.
2. **Make the octet leaf a real bulk run (needed for base64 or any non-flat shape).** In `advance_one` (`🧭️tree/🦀️.rs`, before the `U64` fast path at about `:684`), when the frame's owner has `canonical_tree_octets()` or `canonical_tree_octet_source()`, emit the run directly from the slice or `ByteReadSource` from `frame.ordinal`: loop digits and commas (flat form) or base64 characters (planned text form, see `canonical-octets-base64-plan-2026-12-08.md`) into `output` up to `min(output.len(), grant.maximum_copy_bytes / 2, 1024)`, pay once `effect.performed(window.div_ceil(FLAT_BYTES_PER_WORK_UNIT))`, advance `frame.ordinal` by the elements written, and return `copied_items:1, copied_bytes: written`. Quote the same window in `next_demand` (step 1). Delete the per-element `U64` fast path once this exists.
3. **Seal side (`seal:134-196`).** No change is needed for correctness once the tree cursor batches. To save wall time, also let the sealer chain: `ArtifactStoreCanonicalSource::next_work_demand` (`STORE/🧵️canonical-edit/🧳️source/🦀️.rs:~198`) returns `owner.next_work_demand()` (256), so pass `SEAL_MAXIMUM_WINDOW_BYTES` windows through `advance_within(ArtifactCanonicalEditSealCursor::work_window(grant), ...)` (`seal:~114`) in `advance_original` (`:~137-139`, which today calls `o.advance(...)`, the narrow 256-byte form). With a window of 16 KiB the count pass covers 1 MiB in about 64 calls.
4. **Test (language-agnostic, with a second implementation).** In `FW/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/`: a frame holding a one-megabyte `ArtifactCanonicalOctets` driven through `ArtifactCanonicalJsonTreeCursor` with the grant `{items:1, copy:quote, ...}` exactly as the driver builds it; assert (a) output bytes equal `serde_json::to_vec` of the same `Vec<u8>`, (b) total `copied_items` under 4096, (c) the seal's `digest()` equals SHA-256 of the framed serde bytes (`canonical_edit_seal_header_byte` framing).

## Why the earlier probes missed it

`OriginalJsonReceiving` (receiver side) and the durable planner are different consumers. The store sealer is the one place that walks the edit tree at quote-sized grants, and it runs after the apply (`assembling`), which is exactly where run 57 observed the burn.
