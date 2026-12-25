# nest2d editor and viewer (agent nest-artifact-2d editor)

Root: `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d`, parts below `🏅️standards/🔖️1/🪆️subsets/✳️any`.

## State
- Written, NOT compiled. No Rust test has run. One local `repo cargo check` was queued before the 21:30 rule and ended with exit 130 without compiling; fleet checks were refused twice (observation timeout, then a pending macOS consent prompt for network volumes).
- Python checks that ran: scene oracle and the config, transient and presence fixture oracles agree.

## Added
- `🖼️scene` (engine problem, sheets, picking, violations, figures, canvas paint, table, report rows, words).
- `✏️editor`: operations, exchange, command-enum, dispatch, assembly, artifact-editor, windows (layout, parts, stock, report), panels, tools, crates config/transient/presence.
- `👁️viewer`.
- Lines in root `🦀️.rs` (extern crates, `examples`, `scene`, `editor`, `viewer`), workspace and package `Cargo.toml` (config, transient, presence, engine, framework-2d-compute).

## Hooks for the nest job
- `editor::nest2d::tools::nest`: `TOOL_ID`, `run_definition()`, `RunJob`, `Nest2dRunView`, `build_retargetable_tool_run_job`, `build_tool_run_job`; the editor forwards both builders.
- The job agent is editing `🛠️tools/🪺️nest` (job, session, outbox); that folder is theirs from here.
- `scene::{problem, engine_placement, engine_placements, instance_id, instance_key}`.

## Commands still to run (queue closed)
- `repo fleet run cargo check --on=any --lib -- ✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d`, or under the shared lock:
  `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path <root>/Cargo.toml`
  `repo cargo --store=shared --configuration=prototype -- test --no-run --manifest-path <root>/Cargo.toml -p semio-s-artifact-nest-2d -p semio-s-artifact-nest-2d-config -p semio-s-artifact-nest-2d-transient -p semio-s-artifact-nest-2d-presence`
  then `... -- test` for the same packages without the lock.
- `python3 -I <🖼️scene or ✏️editor/{🎚️config,🫧️transient,👥️presence}>/🧪️tests/🔮️oracle/🐍️.py`

## Folders for the taxonomy
`🖼️scene/{🎨️paint,🧾️tables,🔤️words}`, `✏️editor/{🧮️operations,🔁️exchange,🧾️command-enum,🧭️dispatch,🚀️editor-assembly,🪛️artifact-editor,🎚️config,🫧️transient,👥️presence,📌️panels}`, windows `🗺️layout,🧩️parts,🟫️stock,📊️report`, tools `🪺️nest,✋️transform,📌️pin,🧩️add-part,🟫️add-stock,📏️measure`, `🧪️tests/🔮️oracle`.

## Missing
- No third-party oracle for the geometry (the Python oracle uses the standard library only; no shapely installed).
- Leaf descriptors, schema projections and `🔮️oracles/🔣️.json` of config/transient/presence follow the template only partly; repo policy checks not run.
- Viewer has no config/presence schema folders.
- Pointer drag covers move only; rotation is by command and key. No drag of an unplaced part onto the canvas.
- Import takes pasted file content; there is no file picker.

## Registration, gap closing and type review (2026-12-23, second pass)

Still NOT compiled.

- Registration: `semio_s_artifact_nest_2d::{definition, artifact, standard, subset, ArtifactApps}` (`🦀️.rs`, subset in `🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`); solve inference `Inference`/`InferenceSpec` and `inference_descriptors()` in `🧬️schema/💡️inferences/🧮️solve`, served through `SchemaDeclaration::snapshot_inference`. Mutation bridge `🏭️bridge` and `mutation-inventory` targets.
- Editor: rotate handle with angle snapping, part drag from the parts window (`canvasDrop`), `request-import` file picker. `export-report` existed already.
- Scene uses `inferences::conversion`; the duplicate conversion is gone.
- Errors found by reading and fixed: missing `OpText` (config, transient); missing `OpBinaryReceiving` (document, config, transient, presence mutations); missing `CanonicalJsonTree` on the presence mutation; no presence preparation factory; no `Presence` publication lane on six commands.
- Geometry oracle: `🖼️scene/🧪️tests/🔮️oracle/🟦️.ts` (`polygon-clipping`, `d3-polygon`), 6 pass under Node with a `bun:test` shim in the scratchpad (bun is not installed here).
- Evidence: 160 `.rs` files parse with `rustc -Z unpretty=normal`; Python oracles and `nest2d-interchange-harness.py` pass. `rustfmt` is not installed for any toolchain.

Open: compile and `cargo test`; `Cargo.lock`; generated schema index and descriptors; the generic snapshot inference reports no partial layout (cancel only).
