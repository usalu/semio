# c-15: retained flow presence

Replaces the `cold_transient_preparation_factory` stopgap. In stack C after c-14. Dry run of stack C (69 patches) passed; nothing compiled or tested.

- Three set leaves under `✏️editor/👥️presence/🧬️schema/🧬️mutations/`, aggregate with `dsl::Mutations(retained)`; wire shape `{"kind","value"}` unchanged (ToValue/FromValue/canonical/OpText hand-written, binary macro unchanged).
- `FlowPresence` and `CameraJson` are by-value `SnapshotProjection`s.
- Peer rows beyond 256 rows / 65,536 bytes are removed from the decoded presence, camera and hidden previews stay. A decode error was not used: `PeerRosterPublicationStage::DecodeTyped` faults the whole roster on it. The peer side shows no notice.
- Flow inferences crate gains `semio-os-command` (dependency) and `semio-os-store-one-item` (dev): lock refresh needed (follow-up 1 of `apply-all.sh`).
- Schema document index shard `flow.json` edited by hand (four rows); regenerate to confirm. The mutation-source-authority projection needs no change: it lists no presence owner.
- Source limits after all stacks: flow inferences 75 % (24 of 32 files), flow editor unchanged at 94 %.
- Also refreshed against the live split repairs: `99-remove-readtext` (deletion hunk of `📝️text-preview/🦀️.rs`), `b6-file-transfer` (keeps the new `proofs()` accessor).

## Before stack C compiles: lock refresh and schema document index

Run from the repo root, after stack C is applied. Both write tracked files; neither compiles.

- **Lock refresh**: stack C adds dependencies (`semio-os-command`, `semio-os-store-one-item` in the flow inferences manifest), so every `Cargo.lock` that lists the crate is stale and `--locked` commands refuse it. `refresh-locks.sh` runs `cargo update --workspace` (external versions stay) in each lock that lacks a declared dependency; the number is the age in minutes of the oldest manifest edit it must see (1440 covers one day).
- **Schema document index**: the `Mutations` derive finds each payload schema by `$id` in the shards under `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index`. c-15 edits `✏️s/🔌️plugins/🌊️flow.json` by hand (four rows); regenerating confirms it.

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
"$T/refresh-locks.sh" 1440
for manifest in Cargo.toml 🌎️hub/Cargo.toml ✏️s/Cargo.toml 🧰️framework/Cargo.toml; do
  repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path "$PWD/$manifest" > /dev/null || echo "stale: $manifest"
done
repo run @semio-tech/dsl-derive-rs:generate-schema-index
repo run @semio-tech/dsl-derive-rs:check-schema-index
```

If a crate of another machine is missing, run `python3 "$T/bridge-crates.py" "$PWD"` before the refresh.
