# Full Details displayed-revision fence: entity removal slice

## Proven gap

`detail-tree-and-window/🦀️.rs::item_controls` emits `removeSnapshotValue` with only the JSON pointer. `action-bridge/🦀️.rs::snapshot_edit_event_from_action` constructs `SnapshotEditEvent::RemoveValue { path }`, whose closed contract has no displayed revision. The original IFC `CommandWire` accepts exactly `{EditSnapshot:{event}}`, rejects other wrapper fields and reconstructs the event into a command using `snapshot_edit_command_from_original`. `IfcDetailsWork::step` calls `address.advance` against its captured operation snapshot; `AppOperationContext.canonical_base_revision` names the revision captured at command admission, but the command does not carry the revision that produced the clicked control. Its publication fence protects subsequent changes, not a stale UI command admitted after a reorder.

The native reactor also filters `UiIntent` against the current UI patch-tree revision in `⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs`, with `DEFAULT_REVISION_TOLERANCE = 1` from `semio_ui_runtime`. That guard is real but uses a different revision domain and explicitly permits one trailing UI revision; it does not attest the rendered artifact publication revision at command admission.

The neutral `details-revision-gap.json` and `details-revision-gap.test.ts` swap the visible wall #16 with project #8 before a previously displayed `/entities/15/args/2/value` command is admitted. The actual IFC4x3 TypeScript declaration-aware mutation resolves #8; independent `fast-json-patch` confirms that pointer. Diagnostic run `20261227T035952568Z-56843-k2c8w1` passed because it exposes the bug; it is not evidence of a fix. Full Details behavior was not changed. The selected-object surface is read-only: TextEditor Apply does not transmit the displayed publication revision, and instant actions are likewise suppressed.

## Atomic IFC4x3 entity-remove protocol slice

1. Define one IFC4x3 action, for example `removeIfcEntityAtRevision`, with a closed schema containing an absolute entity path, stable entity ID and the full 32-byte render-pinned canonical revision encoded in lowercase hexadecimal. Bind only the existing full-Details entity-row Remove gesture to it. Do not reuse the existing unfenced action as fallback when the new field is missing or malformed. Other full-Details gestures continue on their currently known routes until fenced in their own slices.
2. Add an IFC4x3 command variant carrying the unmodified snapshot edit event plus the mandatory revision. Its command ID, action parser, binary codec, bounded first-step proof and retained tool factory must preserve that revision. `📨️action-bridge/🦀️.rs`, `📜️edit-contract/🦀️.rs`, editor `🦀️.rs` and `🔎️details/command_wire.rs` own the relevant schema, parser and original-wire surfaces. The current wire cursor’s `Outer`, `Inner`, demands, close and reconstruction logic require explicit support for the new variant; silently dropping the extra field or invoking the unfenced `snapshot_edit_command_from_original` is forbidden.
3. In `🔎️details/work.rs`, compare the carried full 32-byte revision against `ArtifactCommandInputs.operation.canonical_base_revision` before `address.advance` or row lookup; after bounded ordinal resolution, compare the carried stable ID against the resolved entity before mutation construction. Reject missing, malformed or unequal revisions with the existing user-visible stale-command fault/disposition. Preserve cancellation and funded ownership/retirement of the original wire and event. Keep mutation publication under its ordinary captured full-revision authority. The ordinary non-retained `handle` route must either perform an equivalent operation-bound check or explicitly refuse this gesture; it must never bypass the fence.
4. Extend `render_snapshot_details_provider_revisioned` through an explicit per-editor render policy, rather than altering all Stdio editors’ actions. Only the entity-row remove uses the new action. Other controls and full Source behavior remain available. The shared UI window publisher is a separate owner and should not be modified without coordination.

## Required verification

- Neutral vectors: exact revision, changed revision after an insertion/reorder, absent or malformed full revision, maximum stable ID, duplicate entity identity, missing entity, cancelled work and unchanged document on refusal.
- Rust retained-owner tests: real control action → parser → original incremental `CommandWire` → command → pre-address revision refusal → no mutation/publication. Prove matching revision removes intended stable ID and its inverse restores it. Exercise each funded yield boundary, cancellation and ownership retirement.
- Browser tests: render entity #16, induce a real concurrent reorder before action admission, click the old remove target and observe the user-visible stale feedback and unchanged IDs; then refresh and remove #16 successfully, undo, and export/reopen. The currently installed earlier proof cut cannot validate this future change.
- Ensure generic edits and other artifact editors retain their behavior. Add explicit schema, TypeScript/Rust parity and an independent revision/vector oracle. Run coordinated native typecheck/tests and browser acceptance before staging any newly built artifact.

The slice necessarily crosses the shared snapshot action contract and the shared IFC original receiver. Adding a revision only to browser arguments or only to a newly constructed editor command is insufficient because the original receiver currently drops any wrapper other than its sole event. No runtime fallback or partial production protocol has been added.

## Schema-first preparation

`remove-entity-at-revision.schema.json` and `remove-entity-at-revision-cases.json` beside the IFC4x3 editor define the closed proposed action and neutral vectors. Independent AJV plus BigInt oracle `remove-entity-schema-oracle.mjs` passed eleven examples, u64 ID boundaries and full revision shape checks (`20261227T041934017Z-67701-2nv7ut`). This specification is not registered, dispatched, or connected to the runtime; no removal behavior has changed.

## Exact revision identity boundary

`render_operation_publication_revision` forms the UI u64 from the first eight bytes of the 32-byte `canonical_base_revision`. The earlier u64-only proposal would therefore compare the existing UI revision lane, not the complete content revision. No guarantee that the omitted bytes are determined by the lane has been established. The revised schema requires the full authority; `doc.render_operation().canonical_base_revision` exposes the exact bytes at retained IFC render, but they have not been carried through action dispatch or the original owner. The revised schema remains unwired.

## Actual receiver contract test

`original_wire_refuses_unrecognized_revision_and_identity_without_fallback` exercises the real retained `CommandWire` under `OriginalWorkFixture` using both an augmented `EditSnapshot` wrapper and the proposed new wrapper, including every funded cancellation prefix. It asserts the existing closed receiver refuses both rather than silently accepting unverified authority. This native test is authored but has not run while release capacity is reserved; it describes the existing safety boundary, not a functional fence.

The hosted test now reads the neutral `unattested` cases from `command-wire.json`; independent Rust syntax and JSON fixture parsing passed (`20261227T042103648Z-83860-lxysrz`), not native execution.
