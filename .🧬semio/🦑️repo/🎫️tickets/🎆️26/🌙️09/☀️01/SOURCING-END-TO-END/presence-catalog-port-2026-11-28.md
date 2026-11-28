# Presence and catalog:out port, 2026-11-28

## Row 135, presence

Findings
- The framework has a full presence mechanism: `PresencePeer` wire records (actor, color, `PresenceInteraction` per domain, typed app presence pack), the peer roster (`PeerPresenceRoot`), `InteractionView::peers_selecting/peers_hovering`, the `PresenceBar` roster (`#s-presence-peers`, role list, en/de labels) and `PresenceUpdate` marks.
- Sourcing already declares what it needs: the `rows` interaction (granularity `object`) has `selection.broadcast = true` and is bound to Pool, Curated, Grid and Preview. Its typed presence `SourcingCurationPresence` (grid camera, schema-first json/ts/graphql/proto/rs) exists, but nothing publishes it: no sourcing command sets the camera, and no other plugin outside shooting and puzzle2d does either. Left as is.
- The inventory row ("only empty placeholders") was stale for the schema and declaration; the placeholder dirs under the windows are empty by design.

Not implementable here (precise)
1. Transport: presence reaches other sessions only through a hub. The 6081 host runs `S_LOCAL_ONLY=1`, `S_HUB_URL=""`; the vite plugins have no presence relay; `#s-presence-peers` stays "No one else is here". Folder sync is persisted local-only (history journey: the second context keeps its own document), so it carries no presence either. No `os-hub` binary exists in the tree and the hub needs fd-3 supervision, sign-in, a space, and a trusted catalog of every plugin wasm; not buildable within the memory limits.
2. Rendering: the framework derives peer marks only for `Component::Tree` nodes carrying an `interaction_domain` (`instance-root` `derive_node_presence`); Pool and Curated are table surfaces (scene lanes) and the React `UiPresenceOverlayEntry` carries own hover/selection plus notes, not peer marks. Showing a peer's selected row in a table or the Grid is a framework change across `TableScene`, the stamp walk and the React table; not minimal, not done.
So the two-context "see each other" journey step cannot run; the journey asserts what the local host can.

Added tests (Rust, `✏️editor/👥️presence/🧪️tests/🔬️unit/🦀️.rs`, wired into the `editor_app` target)
- `the_rows_domain_broadcasts_and_every_window_binds_it`: broadcast true, granularity object, all four window kinds bind `rows`.
- `a_peers_selected_row_reaches_the_roster_without_touching_the_document`: a peer record selecting a row survives the wire, enters the roster through the real ingress, changes no document and is retired on departure.
Both pass. Known gap: the send half (local selection into the ephemeral lane) is not asserted; an attempt via `interactionSelect` left the lane interaction empty in the fixture and was dropped rather than guessed.

## Row 111, catalog:out

- Declaration: `sourcing_curation_io()` (`catalog:out`, Out, `Kit x Type`, kind `kit.catalog`, Many); export in `export_media`. Consumer: puzzle3d `kit:in` (`import_media` upserts `objectKinds`, ignores unknown top-level keys). No graph app that connects the port is servable, so there is no browser check of the port itself.
- Finding: the port carried the whole stock, not the curation, and no counts. Fixed in `sourcing_catalog_fragment`: `objectKinds` are now exactly the curated kinds in curation order (ids missing from the stock are dropped) and a sibling `curated: [{id, count}]` carries the counts. Uncurated means empty lists.
- Oracle (language-agnostic): `🧪️tests/🧫️fixtures/🔌️catalog-out/🔣️.json`, read by the Rust tests and the journey.
- Rust tests, all pass: `sourcing_catalog_fragment_carries_the_curated_kinds_and_counts_in_the_puzzle3d_kit_catalog_shape`, `..._is_empty_without_curation_and_drops_unknown_curated_ids`, and `sourcing_curation_io_and_catalog_export_round_trip` (drives `curationSetCount` commands, exports the port, compares with the oracle and the document, then removes a kind).
- Puzzle importer cross-check not added (no dev dependency from sourcing on puzzle); verified by reading that the extra `curated` key is outside the keys it reads.

## Journey

`journey-collaboration.ts` (added to `run-all-journeys.sh` as `collaboration:journey-collaboration`): lone roster is a localized accessible list; two contexts of one host stay isolated; the curated kinds and counts typed in the UI equal the oracle (names localized); removal drops the kind. 8/8 PASS in en and de on 6081 (4 steps each).

## Files
- Product: `🧬️schema/💡️inferences/🦀️.rs` (fragment), its unit tests, `✏️editor/🧪️tests/🌉️actions/🦀️.rs`, `✏️editor/🧪️tests/🎯️targets/📱️app/🦀️.rs`, new `✏️editor/👥️presence/🧪️tests/🔬️unit/🦀️.rs`, new fixture `🧪️tests/🧫️fixtures/🔌️catalog-out/🔣️.json` (all under the sourcing curation standard `✳️any`).
- Ticket: `journey-collaboration.ts`, `run-all-journeys.sh`, `presence-catalog-cargo.sh`, this report.
- No wasm rebuild: neither `export_media` nor the presence tests are exercised by the browser host; descriptors unchanged.
