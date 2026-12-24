# Runtime report: execution path of the conversion graph

State on 2026-12-23: written, **not compiled and not tested**. The one `cargo check` was cancelled by the coordinator before it reached these crates. Nothing below is verified except the route fixture generator (Python), which ran and wrote 19 cases, 215 queries.

## Written

### Router (4)
- One search, `best_io_route` in `🧰️framework/🔨️modules/🚪️io/🧭️route/🦀️.rs` (exported by `semio-framework-io-schema`, limit `IO_ROUTE_MAX_HOPS = 8`): highest minimum fidelity, then fewest hops, then byte-wise coordinates compared hop by hop. One breadth-first search per fidelity level.
- `resolve_route` (io mechanism) and `resolve_io_route` (host) call it; the path enumeration is gone. Workflow callers ask for 8 hops.
- TypeScript twin in `🎠️kernel/🚪️io-router/🟦️.ts`; `localeCompare` replaced by code-point order. `IoEntryGraph.build` now leaves a conflicting plugin out and lists it in `conflicts` instead of throwing.
- Shared fixture `🚪️io/🧭️route/🧫️fixtures/🔣️.json` (expected routes from exhaustive enumeration, generator `route-fixture.py` here), Rust test `🧭️route/🧪️tests/🦀️.rs`, TypeScript test `🚪️io-router/🧪️tests/🟦️.ts` with graphlib as oracle (added to the framework vitest include).

### Descriptor schema (1)
- `contributions.ioEntries` rows are now `{from, into, fidelity, sniffs}` (`io_schema::IoEntryDescriptor`, serde remote derive in the manifest crate). `IoEntryDirection` and the old row type are gone; composer rows stay in `composerEntries` only.
- `describe` emits them from `io_mechanism::io_native_entries()`. Projection rows and the generated manifest TypeScript were edited by hand. MCP catalog ids are now `<plugin>.io.<from>:<into>`.

### Host graph (2)
- Node host registers `descriptor.contributions.io_entries`.
- Browser: `descriptorIoEntries(manifest)` (descriptor admission, strict parse) feeds `ioEntryGraph` in the shell's artifact-opening catalog. Nothing consumes it yet.

### `io-run` across plugins (3)
- New `Effect::IoRun {req, source, target, payload}` (payload is JSON `IoPayload`), wired through WIT conversions, the wire mirror, the TypeScript effect type and the guest SDK (`io_run` no longer fakes an `io-compose`).
- `IoRouter::settle_effect` (`🚪️io-router/⚡️effects/🦀️.rs`) answers `IoRun`, `io-routes` and `io-identify` after the turn has returned; the node host settles them after each command (at most 64 per command, cancellation checked between them).
- Deadlock: `run_io`/`identify` take `in_flight: Option<&str>`. A route with a hop of the in-flight plugin is refused before any hop runs; only post-turn settlement passes `None`.
- Law `io_router_runs_a_requesters_own_route_after_its_turn_returned`: three plugins, the requester owns the first hop, each hop runs a real run function under `run_entry`, the job transport is injected (no wasm component).

### Composed carrier (contract "Composed artifacts")
- `io_mechanism::open_imported_document(payload, document_id, parent_spr)` keeps a carrier's members and rebinds them to the new document (`rebind_member_envelope_pack`). Without the rebind, the loader prunes them, because the importer's parent id is not the document's.
- MCP initial-content import uses it. Law: `an_imported_carrier_opens_with_its_members_owned_by_the_new_document`.

### Request from `formats`
- Raw UTF-8 bytes are now also sniffed by text-carrier entries (`IoPayload::carriers`; guest, host and TypeScript). Law: `identify_sniffs_utf8_bytes_as_text`. This covers identification only: the identified hop starts at the text carrier, so the caller must hand the route a text payload.

## Verification, in this order
1. Check (the coordinator holds the original command; `semio-os-io` added):
   `repo cargo --store=shared --configuration=prototype -- check --keep-going --message-format=short -p semio-framework-io-schema -p semio-framework-manifest-plugin -p semio-os-io -p semio-os-kernel -p semio-plugin-host-routers -p semio-plugin-host -p semio-plugin-extension -p semio-os-mcp -p semio-os-run -p semio-os`
2. `repo test-rust -- 'semio-framework-io-schema::route::tests::shared_route_fixture'`
3. `repo test-file '🧰️framework/🔨️modules/🎠️kernel/🚪️io-router/🧪️tests/🟦️.ts'`
4. `repo test-file '🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧪️createturnoutcomebroadcast/🟦️.ts'`
5. `repo test-rust -- 'semio-os-io::io_mechanism::laws::route_is_deterministic' 'semio-os-io::io_mechanism::laws::route_respects_max_hops' 'semio-os-io::io_mechanism::laws::identify_only_sniffs_carriers' 'semio-os-io::io_mechanism::laws::identify_sniffs_utf8_bytes_as_text' 'semio-os-io::io_mechanism::laws::an_imported_carrier_opens_with_its_members_owned_by_the_new_document'`
6. `repo test-rust -- 'semio-framework-manifest-plugin::package_descriptor_value_codec_tests::package_descriptor_first_party_codec_preserves_serde_wire_and_required_fields'`
7. `repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️unit/🦀️.rs'`
8. `repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛂️describe/🧪️tests/🔬️unit/🦀️.rs'`
9. `repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/📡️wire-effect-round-trip/🦀️.rs'`
10. `repo typecheck -- '🧰️framework/🔨️modules/🎠️kernel/🚪️io-router/🟦️.ts' '🧰️framework/🔨️modules/🎠️kernel/🛂️descriptor-admission/🟦️.ts' '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📬️artifact-opening/🔶️catalog/🟦️.ts'`
11. `repo run @semio-tech/framework-rs:generate` and confirm it leaves the hand-edited manifest TypeScript unchanged.
12. **Required before any host runs:** `repo components describe --all --profile prototype`.

## Must know
- The committed descriptors (40 with `ioEntries`, 487 rows) still hold the old row shape. Rust, MCP and browser decoding of them now fails until step 12 regenerates them. No plugin source needs a change for this.
- `Cargo.lock`: added `semio-framework-io-schema` to `semio-framework-manifest-plugin`; the new dev-dependency of `semio-plugin-host` (`semio-framework-test-original-snapshot-owners`) is left to cargo. An earlier script of mine added and then removed one line in the nested `Cargo.lock` files; their other differences are not mine.

## Open
- Progress per hop and cancellation inside a hop (5); diagnostics of every hop: `semio.io-run` returns only the payload, so losses do not reach the caller yet.
- UI "Import"/"Export as", MCP `artifact.export` with a target and `artifact.import` (6).
- Effects are settled by the node host only. The MCP artifact channel, the wgpu shell and the browser host do not settle `IoRun` yet. The synchronous `io-run`/`registry-query` async imports stay `not_wired`.
- The workflow media import still turns the route's output into JSON, so it can open neither native packs nor composed carriers.
- No route through real wasm components has been executed.
