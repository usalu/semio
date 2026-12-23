# 👯️ Two editors did not converge (`two_instances_converge_disjoint_edits_via_backbone`)

Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/`.

## Cause (two faults, the first hid the second)

1. **Test law never sent the edits.** Remodel installs `with_original_edit_message` (remodel `✏️editor/🎛️artifact-editor/🦀️.rs:64`), so a typed publication only queues its events in the store's original outbox (`🏪️store/⚙️engine/🧳️bundle/🦀️.rs:392`). The reactor turn drains it (`🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/📥️atomic-receive.rs`, `advance_original_atomic_outbound`). The law only called `tick_backbone`, which reads inbound messages.
2. **Product bug: the receiver could not decode them.** That queued payload is `op` + canonical JSON (`🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs:72`). Only atomic group ingest translated it (`🏪️store/⚙️engine/🧳️bundle/🧩️atomic-ingest.rs`, `normalize_operation`). The ordinary `ingest_remote_merge` (`🏪️store/⚙️engine/🧳️bundle/🦀️.rs:651`) passed it to `OpBinary::decode_op`. With delivery fixed, the test failed with `module.vcs deserialize error: malformed artifact operation at offset 0: truncated at offset 115`.

## Real two-person session

Affected, by code reading plus fault 2: `tick_backbone` → `pump` → `ingest_remote_merge` is also the runtime's path for non-atomic hot-port messages (`plugin_receive_document_backbone`). Delivery itself was fine in the runtime. Not reproduced with two live apps.

## Changes

- `🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws/🦀️.rs`: `deliver_document_outbound` (the reactor's `PluginApp` calls) in the convergence and both ingest-idempotence laws; convergence must differ from each side's own state and survive the checkpoint.
- `🏪️store/⚙️engine/🧳️bundle/🦀️.rs`: `ingest_remote_merge` normalizes the payload first.
- `🏪️store/⚙️engine/🧳️bundle/🧩️atomic-ingest.rs`: `normalize_operation` is `pub(super)`.

## Test result

`sh 🐍️cargo-editor-test.sh two_instances_converge` (frozen copy `~/.rb/rm`, holding these three files byte-identical to live): `test editor::remodeling::unit_tests::two_instances_converge_disjoint_edits_via_backbone ... ok`; `1 passed; 0 failed; 121 filtered out`, exit 0, finished 19:46 CET. Before fault 2 was fixed the same test, with delivery added, failed with the decode error above.

## Not proven / open

- No other app using the law was built or run.
- The native sync actor writes envelope payload bytes straight into the `.spr` history (`🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs`, `envelopes_from_history_edit`, `history_edit_from_envelope`); whether an `op`+JSON payload reaches that log and then fails to load is not checked. The hub was not checked either.
- A later command announced synchronously could overtake events still queued in the outbox; not examined.
- Frozen copy only: dropped the extra `A::import_maximum_bytes(..)` argument in `🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`, because the live tree is half-changed there (the callee `admit_args` takes one argument). Live is untouched and does not compile at that spot until its author finishes.

## Follow-up: persisted format, ordering, a second app

### Persisted format (op + canonical JSON could reach `.spr`)
Confirmed by reading the code. The original edit message carried `b"op"` + canonical JSON. The native sync actor decodes envelopes
and writes `diff.payload` verbatim into `.spr` (`history_edit_from_envelope`, called from `persist_operations` for the device's own
events and for events from the hub); every cold reopen decodes persisted payloads with `OpBinary::decode_op`. So both the sender's and
a peer's folder copy would not reopen. The hub's check-in path replays through store ingest and prints from the store, so it decoded
correctly only because of the reader-side normalisation.

Fix at the one place the format is decided: `prepare_original_message` (`🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs`) encodes causal
payloads with `OpBinary::encode_op`. The reader-side `normalize_operation` is deleted. `same_event` no longer compares `target`
(derived from the payload; the normaliser used to overwrite it). The envelope constructor moved to `HistoryEdit::from_envelope`
(`semio-os-spr`) so the sync actor and the law share it.

### Ordering (a later command could overtake the outbox)
Confirmed by reading the code: `flush_outbound` sent history transitions straight to the backbone while typed edits still waited in
`original_outbox`, which only reactor turns drain. Fix: `flush_outbound` keeps events while the outbox holds rows;
`advance_bound_document_outbound` then queues them into the same FIFO (`queue_authored_events`);
`original_document_outbound_pending` counts them.

### Law and fixture
`assert_sent_events_reopen_cold` (paired-apps laws): edit, checkpoint commit before delivery, events arrive in causal order, and a
`.spr` built from them on the genesis pair reopens. Remodel test `sent_edit_and_checkpoint_events_reopen_cold`, fixture
`✏️editor/🧪️tests/🧫️fixtures/📮️sent-events/🔣️.json`. No third-party oracle for this law.

### Runs (frozen copy `~/.rb/rm`, 2026-12-22 evening)
- `sent_edit_and_checkpoint_events_reopen_cold`: passed (1/1).
- `two_instances_converge_disjoint_edits_via_backbone`, rerun after the format and ordering changes: passed (1/1).
- Not run: the rest of the remodel editor suite, the store engine, operation wire, atomic ingest, sync actor and DummyApp laws,
  the hub. The reopen law was never run red against the old code, so both defects rest on reading the code.
- The stricter convergence law was not tried on another app. `lowpoly` model and the `note` unit tests did not compile for
  reasons in their own crates or other changes; the queued `shooting` run was stopped to free the build queue and disk.
- The law reopens a `.spr` built with the sync actor's envelope constructor; it does not drive the actor, a hub relay or a hub
  checkpoint.

## Config lanes: persisted `encode_op` against the registered reader

Read, not run. Persisted window config history is written by `print_document_pack` → `history_op_payloads` → `encode_op`
(`🪟️window/🎚️config/🗄️store-owners`). Cold load (`📦️typed-pack-load/🛬️native`) hands `payload.binary` to the reader the lane
registered on its operation wire.

- Remodel is not affected. Its three window configs register `with_original_wire_value_receiving()` (binary reader) and its
  document vocabulary `artifact_persisted_wire_value_operation!`. The existing law
  `remodel_window_ownership_runtime_isolates_renders_and_reopens_six_windows` already saves settings in six windows and restores
  them through the production window config load, so no second law or fixture was added.
- Affected by reading: lanes registering `with_original_receiving()` expect `op` + JSON. `note` composite window is confirmed to
  persist `dsl::variants_binary::encode_op`, so its saved settings would be refused on cold load. The same registration appears in
  trinity rewriting, reasoning wires canvas, xlsx worksheet pin, energy model (viewer, editor, config), raster config, process3d,
  and in document wires of gismap, gisterrain and wfc. Their `encode_op` was not checked one by one, and whether the document
  wires reach the same load path was not traced.
- Proposed fix, not made (other plugins, no builds allowed): each of these lanes registers the reader of the bytes it persists
  (`with_original_encoded_binary_receiving()` plus `OpBinaryReceiving`), with one cold-load law per lane.

The reopen law now has a negative case: the same history with `op` + JSON payloads must be refused.

### Runs after the negative case
- Remodel editor, 5 passed: reopen law (the injected `op` + JSON history is refused: "malformed artifact operation ... truncated"),
  the three window-ownership tests (settings cold reopen) and the one preparation test matched by the filter, and convergence.
- `semio-os-store-engine --lib` contains no tests (0 run). The store laws are in `semio-os-store-tests-NN`.
- Store law packages: not run to completion. The coordinator stopped the build and runs them at the end. Affected by these
  changes: `semio-os-store-tests-01` (bound document outbound), `-03` (remote ingest), `-04` (backbone attach, document codec
  replay). Command per package, from the repo root:
  `sh <ticket>/🐍️cargo-framework-test.sh "$HOME/.rb/rm/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/<dir>/📦️packages/🦀️rust" semio-os-store-tests-NN ""`
  with `<dir>` = `🏙️bin-01`, `🌈️bin-03`, `🌌️bin-04`. The frozen copy differs from live in several store files (other agents'
  newer changes), so offer those first to test the live state.
