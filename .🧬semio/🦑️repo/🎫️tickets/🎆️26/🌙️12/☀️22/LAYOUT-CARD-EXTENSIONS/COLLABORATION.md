# 🤝️ Layout collaboration (lane `hub`)

`E` = the Layout editor folder. **Nothing below was compiled or tested**: every build waited for a compiler lane or was cancelled.

## Done (written)
- Descriptor parity test `🌎️hub/🧩️compositions/📏️layout/🧪️tests/🛂️committed-descriptor/🦀️.rs` (`[[test]] committed_descriptor`, dev-dependencies in that crate's `Cargo.toml`). The committed descriptor has no `exportDxf`/`exportDwg`, so it must fail until regenerated: `repo run workspace:components -- describe layout --profile prototype`.
- Two-client tests `E/🧪️tests/🔬️unit/🤝️two-client/` (module `two_client` of `semio-s-artifact-layout-layout-editor-tests`, fixture `🧫️fixtures/🔣️.json`).
- Framework: `PeerPresence.presence_pack`, capped at `PRESENCE_PEER_WIRE_LIMITS_V1.maximum_presence_pack_bytes` (re-exported in spr), test constructors updated. The type is plugin-internal: no WIT, wire, TypeScript or schema form. It is copied once per roster adoption, not per render.
- Presence: `E/👥️presence/🦀️.rs` (`LayoutPresence` = page and drag ghosts; 100 ms throttle, changes only; bad bytes are no presence; `peer_layers` paints selection, drag and name, "Guest"/"Gast"), tests in `E/👥️presence/🧪️tests/🔬️unit`. Selection comes from the framework's shared interaction. Wired into the retained factories (lane `Presence`), the play app (`type Presence`), the interaction snapshot, and one call in `canvas::prepare_render_work` (no call in `canvas_layers`).

## Open
- Compile and run everything. The two-client expectations (text/text, layer delete/frame add, move/delete, page delete/frame edit) were reasoned, never observed; a failure there may be a real conflict defect in the schema lane's mutations (missing targets return `error`/`fatal`).
- "A refused edit tells the user" is not asserted: the harness only prints history messages when a scenario fails.
- Connection loss is covered only as delayed delivery in the fixture, not in a browser.
- Draw's presence tests and the plugin peer tests: not run.
- A peer's cursor and viewport are still drawn when they view another page: `PresenceWindowView` has no page field (not started).
- The framework's typed roster decode still refuses the whole roster on an undecodable pack (`👥️peer` `DecodeTyped`, as before this change).
- Generated `E/👥️presence/🧬️schema/*` still projects `NoPresence`: run the `surface-schema` generator.
- The frozen build clone lacks the two framework changes until refreshed.
- Signed-original browser scenario (`HUB_E2E`): not run.

## Tests that matter
`two_client::concurrent_edits_converge_and_keep_every_edit`, `two_client::undo_after_a_foreign_edit_keeps_the_replicas_converged`, the three tests in `E/👥️presence` (crate `semio-s-artifact-layout-layout-editor-commands-2`), `committed_descriptor` (crate `semio-hub-layout`).
