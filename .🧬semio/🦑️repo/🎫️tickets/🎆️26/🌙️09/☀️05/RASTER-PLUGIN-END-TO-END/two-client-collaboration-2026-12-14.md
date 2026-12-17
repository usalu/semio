# Raster two-client collaboration, lightweight verification (2026-12-14)

## Decision

The browser route (`os-hub:dev-collaboration` plus `raster-collab-*.ts`) is blocked by the products-image lease, a release-profile trusted catalog build and a headed-Chromium slot (see `collaboration-products-lease-diagnosis.md`, `raster-collab-release-launch-plan.md`). The repository already owns a lighter, faithful machinery for exactly this question, so Raster now reuses it instead:

- Two real registered mounted Raster apps (`EditorApp<RasterPlayApp>`, the production editor, the production `RasterMutation` domain and the production fill-region pixel pipeline), each under its own actor.
- The framework document backbone (`MemoryBackbone`, `attach_backbone` announces genesis and the complete event log, `tick_backbone` folds), the same transport contract the Hub document socket drives. The same pattern is used by the Flow, DAG, Sequence, Remodel and Animate editors (`assert_two_registered_instances_converge`, `two_instances_converge_on_disjoint_edits`) and by the CAD short-drop test (`🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️convergence`).
- Raster already had one such test (`two_instances_converge_disjoint_layer_edits_via_backbone`, layer tree only: no pixels, no cut, no history comparison, both clients under the same actor).

Hub-level coverage that already exists and was not duplicated: `🌎️hub/🧪️tests/🤝️two-client-document` (real Hub binary, sockets, presence, restart) and `🌎️hub/🧪️tests/🤝️dev-collaboration` (headed UI). The ticket-local browser scenario stays the later UI acceptance; it is not needed to prove event convergence.

## Added (source, not ticket-only)

All under `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/`:

- `🧫️fixtures/🤝️two-client-collaboration/🔣️.json`: language-agnostic scenario (authors, four 4x4 blank pixel layers, phase 0 "connected" edits, phase 1 "relay-cut" edits, independently written expected RGBA per edit; the same expectations the Sharp oracle in `raster-two-client.fixture.json` states).
- `🔬️unit/🤝️two-client-collaboration/🦀️.rs`: two tests, registered by one `include!` line appended to `🥣️layer/🧪️.rs` (crate `semio-s-artifact-raster-raster-editor-layer-tests`, lib tests).
  - `two_raster_clients_converge_after_a_held_relay_cut`: A and B open the same printed base document under actors `author-a`/`author-b`, join one backbone, A bucket-fills l1 red and B fills l2 green, both fold and must hold identical documents, identical full RGBA of every pixel layer (compared to the fixture's expected bytes, not to each other only) and identical history mutation ids. The relay is then cut by withholding delivery: A fills l3 blue, B fills l4 yellow; each must see its own edit immediately (local responsiveness, no freeze) and must not see the other's, and the two documents must differ. On resume both fold and must again hold identical document, full RGBA (all four layers painted) and history (one mutation per distinct edit).
  - `two_raster_clients_converge_after_a_dropped_connection`: the harsher cut. A's l3 fill is published but never delivered, then both ends are detached (the connection and its in-flight frames die), B fills l4 while detached, and a brand new backbone pair is attached; the attach announce of each full log must recover the lost frame and the offline edit with the same convergence assertions.
- Concurrent edits to the same layer are intentionally out of scope (separate conflict test), as the prerequisites note requires.

## Verification status

Command (managed, shared store, prototype, one core):

    SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-raster-raster-editor-layer-tests --lib two_raster_clients -- --nocapture

Output: `🗑️generated/two-client-test-1.txt` (ends in an `EXIT <code>` line when finished). See the result section at the bottom of this file.

Static review before the first compile: every API used was copied from a compiling sibling (`context::app`/`dispatch`, `load_document`, `settle_registered_typed_operation`, `FillRegion`/`SetBrushColor` payloads, `layer_pixels` image read from `stroke-stream-transactions`, `history_snapshot().upserts` rows from `fill-tool-transactions`).

## Result (as of hand-back)

NOT YET RUN. The managed cargo invocation is still in the capacity queue (about 21 minutes at hand-back: "not enough free memory, need 2620 MB", behind other agents' graph-plan and MCP staging builds, memory warden suspending new starts). No rustc for this crate had started, so there is no compile result, no test result and no defect finding yet. The queued background process is still alive and will write its outcome and an `EXIT <code>` line into `🗑️generated/two-client-test-1.txt`. Do not start a second copy while it is queued.

To read the outcome: `tail -n 60 "🗑️generated/two-client-test-1.txt" | grep -v '^Waiting for'`. Expected passing evidence: `test unit_tests::two_raster_clients_converge_after_a_held_relay_cut ... ok` and `... after_a_dropped_connection ... ok`. If the dropped-connection test fails on the reattach announce, that is a real convergence/reconnect defect in the store backbone (`attach_backbone` announce path in `🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump`) and is the thing to fix next; a failure of the held-cut test would point at the Raster mutation fold instead.

The test should be deleted from `🗑️generated` only after this result is recorded; delete the generated folder when the ticket closes.

## Update: first run result (run 20261214T001948565Z-3945-bikncy, exit 101)

The queue released and the build reached compilation, then failed in a dependency that is not part of this work: `semio-plugin-retained-command` E0063, `🧯️raw-allocation-close-oracle/🦀️.rs:7` builds `ArtifactRetainedCommandJob` without the new field `aligned_checkpoint_steps` (declared in `🧵️retained-command-job/🦀️.rs:129`). This is another agent's in-flight edit in the framework retained-command modules, which this task must not touch. The Raster test file was not reached, so there is still no test verdict.

A single retry was started (`🗑️generated/two-client-test-2.txt`, ends with `EXIT <code>`); it is queued for capacity again. It will fail the same way until the retained-command owner fixes the oracle initializer. When that lands, rerun the command above unchanged.
