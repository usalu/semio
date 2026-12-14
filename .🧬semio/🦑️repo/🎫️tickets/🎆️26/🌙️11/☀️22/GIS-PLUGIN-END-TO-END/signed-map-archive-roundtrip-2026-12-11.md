# Signed Map Archive Round Trip

The optional signed Map flow now imports the exact bytes and suggested filename from its own exported archive through the Map Editor's document import action and browser file chooser. It records all Map Editor session instances before import, waits for a new visible instance, and checks its restored positions and feature history by undoing and redoing the edit. The document ID is not assumed to change. Existing acceptance stages stay unchanged unless the opt-in is set.

Run the existing signed Map stage with `SEMIO_GIS_MAP_ARCHIVE=1 repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs shell-map`, or pass `--map-archive` directly to the signed shell verifier.

The isolated harness passed two cases, including rejection of missing restored history, after initially failing because the assertion module did not yet exist. The shell verifier passed Node syntax checking. The harness stubs Playwright and does not prove that the real import mounts the expected session or restores its history. No browser or build was run here; physical signed verification remains pending.

## Focus ownership fence

The imported Map's session must now be the only visible Map Editor session both before and after each inspector, positions, history and replay callback. A switch to the original session therefore fails before it can supply the evidence. The shell's focused-program implementation selects the active spawned program for its window rendering and its history projection; the window identity attributes publish that program's actual session instance. The fence depends on that existing renderer contract and intentionally fails if both Map sessions are visible.

The stub harness now passes four cases. It reproduces the former false positive when the original owns the canvas, and also checks a focus change during inspection. These checks do not replace a real browser run or prove the application's focus behavior against a live signed session.

## Feature content visibility audit

The add-feature command stores the supplied unique label together with the generated position id and lon/lat. The public Artifact panel renders only feature ids, and Inspection renders the selected id and collection kind, not label or coordinates. A map hover popup can render the label, but the existing signed flow does not establish a deterministic projection or hover target for the added point; treating a canvas hover as reliable would invent a new browser assumption. The GeoJSON composer preserves label and coordinates, but the Map editor declares no export formats and the current signed shell action exports the binary document archive, not GeoJSON. No reliable existing public action to read that specific payload was established. The opt-in assertion therefore remains limited to recovered feature count and history/undo/redo under its imported-session fence; it does not yet prove the specific label or coordinates. No production or acceptance code was changed by this audit.

## Archive Pack decoding audit

The public document archive decoder extracts parent Pack, parent SPR, and owned-member envelope bytes, but does not decode feature content. GIS Map positions are stored in the parent snapshot's typed native Map record; its Rust ArtifactPack implementation unwraps a Semio envelope, decodes the document with the Map DSL record spec, then reconstructs its indexed Value graph. Generic TypeScript Pack wire decoding is a different wire-value interface. The child envelopes do not contain the new position. No independently tested TypeScript GIS Map document decoder or identity-normalizing semantic comparison was identified, and raw parent byte equality across archive adoption is not supported by an established identity/history contract. This audit therefore adds no binary comparison and does not claim that the exact feature label or coordinates were recovered.

## Signed Map command routing correction

The standalone retained GIS2D acceptance physically passed Add Feature and undo via the app's Document command. The signed verifier had the same stale window Actions-pane assumption for Add Feature and also treated Export Document and Import Document as window actions. The Map manifest declares Add Feature as an app command; the framework injects both archive transfers as app-owned Transfer commands. The signed Map flow now uses the same feature command route and opens the Transfer category for the real download and file chooser. Its imported-session fence and exact count/history/undo/redo checks remain.

The command helper and archive fence passed seven focused stub tests, and the shell script passed Node syntax checking. The standalone physical result covers the feature helper, not the signed transfer commands or archive import. The existing viewer check establishes only that its window exposes no Add Feature action row or button; it does not inspect the command dock. No signed browser was run in this correction.
