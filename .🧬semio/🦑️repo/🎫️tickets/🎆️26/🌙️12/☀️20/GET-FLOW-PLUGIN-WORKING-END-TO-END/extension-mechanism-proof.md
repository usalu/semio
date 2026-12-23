# Flow extension mechanism: trace, fixes and proof (23 Dec 2026)

`FL` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`, `E` = `…/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `F` = `✏️s/🔌️plugins/🌊️flow`.

## 1. Trace: from declaration to what a person sees

| Contribution | Declared | Registry (`FL/📔️registry`) | Seen |
|---|---|---|---|
| Operators | `register_operator` | contributed stub; evaluation invokes the owning plugin | palette, spotlight, canvas nodes |
| Value types | `register_schema` | `register_schema` | port types of nodes |
| Converters | `conversions` | `conversions` map, `insert_conversions` in evaluation | was evaluated only: nobody could draw the wire (gap 1) |
| Controls | `controls` | checked, in the surface | `E/🕸️NodeGraph/🎛️operator-inputs`, native node facts |
| Displays | `displays` | checked, in the surface | `E/🕸️NodeGraph/📺️displays`, native |
| Templates | `templates` | checked, in the surface | spotlight and catalogue panel "Templates", `addTemplate` |
| Translations | `🌐️translations/🔣️.json` | in the surface | palette, node facts, controls, choices |
| Palette groups | operator `group`, translated `group` | catalogue sections | palette |
| Diagnostics | - | `FlowExtensionDiagnostic` | palette rows, catalogue panel section |

Lifecycle: package (`📦️packaging`) → store (`🔌️plugin/🏪️store/📥️installation`) → watch stream → kernel plugin source → `ShellHost` → `setContributions` → registry → evaluation and catalogue. Native (wgpu) has its own store path and already pushes contributions after install, enable, disable and uninstall (read in `📨️dispatch-app-switch`, not run).

## 2. Gaps found and closed

None of these needs a core edit per extension; all were defects of the mechanism itself.

1. A converter's wire could not be drawn: both host connect paths and the TypeScript connect rules refused differing types. Now a declared conversion admits a wire between two operator nodes (`flow_conversion_between_nodes`; TS `portValueTypesConnectable` for keyboard wiring, wire drop, spotlight and drop-on-wire).
2. Broken or conflicting contributions passed silently. Added diagnostics `invalidVersion` (whole extension), `invalidConversion` (converter does not take the source and give the target), and `duplicateOperator` against Flow's own operators (`artifact.*`), which were dropped without a word.
3. A package carried no component descriptor, so the shell (which admits a module only by `🔣️.json` beside it) could not load a runtime-installed extension. The package now carries it, the store checks owner and version and serves it beside the module.
4. A runtime-installed extension outside the build catalogue was ignored by the shell (filtered by the registry ids), lost on reload, and an uninstall from elsewhere was dropped. The availability events now carry `moduleUrl` and `removed`; the extension source lists and acquires installed modules.
5. Install, update, disable and remove did not push contributions until something else refreshed. A change of the contributing programs now asks for one refresh.
6. Update in the shell loaded the old URL a second time. An install now goes to the store only; the stream loads or hot-swaps.
7. A broken update destroyed the installed version. The store now materializes into a staging folder and swaps on success; it refuses a non-version and a non-WebAssembly component.
8. Refusals were silent. Store refusals and Flow version mismatches (`dependencies` pin) are shown as notices in English and German; a mismatched extension contributes nothing.
9. The installed/disabled ledger was lost on reload. It is now a persisted local-only event log (`os.config.extension-ledger`).
10. The scaffold showed only operators, one control and one display. It now writes a value type, two converters, four operators, a slider and a choice, three displays, a template, translations with choices, two palette groups, a manifest fixture and tests for all of it. No name of an existing extension appears.

## 3. Proof

- Shared fixtures: `FL/📔️registry/🧪️tests/🧫️fixtures/🔣️lifecycle.json` (install, disable, enable, update, broken update, repair, conflicting neighbour, remove, return) and one new case in `🔣️composition.json`.
- `F/🎮️commands/🧩️extension-create/🧪️tests/🔁️lifecycle`: generates `sample`, checks its manifest against the fixture and the JSON schema (Ajv), runs the generated TypeScript check, drives the real store, extension source, ledger, contributions publisher and canvas readers.
- `FL/📔️registry/🧪️tests/🧮️composition`: the registry in Rust and the TypeScript second implementation over the same fixtures. In the TypeScript test the lifecycle cases are decided by that second implementation, not by the Rust registry.

## 4. What ran

**No Rust was compiled or run.** Everything in Rust above is written and read only: registry diagnostics and built-in protection, `flow_conversion_for_types`/`_between_nodes`, the two host connect sites, the package re-exports, the lifecycle test in `🧮️composition/🦀️.rs` and the whole generated extension.

- `semio-os-flow-operators`: one attempt at 20:53 ended in Cargo metadata (the root manifest listed `🎞️gif/🧵️encode-job`, which had not arrived yet). The crate is there now.
- Generated sample extension (`🗑️generated/ext-mechanism-sample`, rendered by the template, lock copied from `ext-harness`): queued since 20:56 for compiler memory and still queued at 22:17 without compiling one crate. The run was left in the queue; its log is `🗑️generated/rust-local/ext-mechanism.log`. Keep the sample folder until it ends.

To run, one after the other, from this folder:

```sh
sh rust-local-test.sh ext-mechanism /Users/ueli/Documents/semio/Cargo.toml semio-os-flow-operators
sh rust-local-test.sh ext-mechanism "$PWD/🗑️generated/ext-mechanism-sample/Cargo.toml" semio-s-plugin-flow-sample
```

The two host connect sites are outside these packages (`semio-os-flow-host-core` and the host authoring crates) and need the coordinator's check build.

TypeScript (`ts-tests.sh ext-mechanism`, and `vitest-one.sh` for the last), all green:

| Suite | Passed |
|---|---|
| extension-create | 4 |
| extension-create lifecycle | 5 |
| registry composition (second implementation) | 4 |
| extension store identity | 9 |
| extension store vite route | 1 |
| contributions push | 10 |
| window fault | 14 |
| wire drop, extension texts, operator inputs, templates, displays, keyboard connection, placement | 8, 4, 20, 3, 4, 7, 8 |
| kernel turn outcome and sources | 53 |
| docklayoutstore (includes plugin sources) | 91 |

Also: the edited shell hook modules and `NodeGraph` import (link) under Bun. The whole `ShellHost` module does not link because of a missing `🧭️TiledMapHost/⌨️map-keyboard` (not from this work). `🔎️renderer-twins` does not run for a missing `📌️pending-layers` (not from this work). Three stale expectations of the store test were corrected (label matrix, schema draft, pinned legacy package label).

Not run: TypeScript type check, the running app, a real component build and browser install, the native shell.

## 5. Open

- Dragging a wire with the mouse on the flow canvas is decided by the DAG board engine (`♾️infinite/🎲️board/⚙️engine/🪛️engine-mutation`, `port_value_types_compatible`), owned by another agent. It still refuses a converting wire. Needed: give the engine the conversion pairs and admit `(from, to)` like `portValueTypesConnectable`.
- Conversions apply between two operator nodes only; a slider or note feeding another type is still refused.
- A spawned program in host mode gets new contributions at its next refresh, not by the change itself.
- The native shell does not check the Flow version pin, and its install path was not tested.
- The manifest's registry-level dependency on the Flow version is checked by the shell, not by the registry.
- The store's watch marker keeps only the last event within 200 ms.
- Component build of an extension (not run): `repo ./✏️s/🔌️plugins/🌊️flow/🧩️extensions/<folder>/📦️packages/🦀️rust/📜️script.ts package`.
