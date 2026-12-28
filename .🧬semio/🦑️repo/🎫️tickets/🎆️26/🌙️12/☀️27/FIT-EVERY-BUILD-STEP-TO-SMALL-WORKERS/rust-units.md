# 🧱️ Seven heavy wasm32-wasip2 release units: causes and two stages (27 December 2026)

Peaks and wall times are the measured darwin-arm64 telemetry. **Nothing staged here is compiled** (no Cargo on the hub).

## Causes (read in code; the link to memory and time is inferred, nothing was profiled)

| Unit | Read | Inferred cause |
| --- | --- | --- |
| `semio-s-artifact-stdio-txt-tests` 2281 MB, 235 s | Not a test crate. `…/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` mounts the standard and subset declaration, io registry, editor and viewer components; its lib declares `TxtApps` with `dyn_enum_close!` over `VcsArtifactApp<EditorApp<TxtEditor>>` and `VcsArtifactApp<ViewerApp<TxtViewer>>`. Only the `#[cfg(test)] mod tests` mounts are tests. | Two instantiations of the whole generic app runtime. |
| `semio-s-artifact-stdio-binary-editor` 2534 MB, 125 s | `💾️binary/…/✏️editor/📦️packages/🦀️rust/🦀️.rs`: `BinaryEditorApp = VcsArtifactApp<EditorApp<BinaryEditor>>` and `dyn_enum_close!`; 509-line `✏️editor/🦀️.rs` with tool jobs typed on `EditorApp<BinaryEditor>` (lines 231-299). | Same: one instantiation of the generic app runtime. The fix belongs in the framework (non-generic inner functions in `VcsArtifactApp`/`EditorApp`), not in this crate. |
| `semio-plugin-actor-input-decoder` 2170 MB, 475 s | `📥️input/🛬️decoder/🦀️.rs:7-9`, one function calling `OriginalJsonOutputSource<ActorInput>::{receive_step,take_step}`. The source is generic (`🫴️unique/🎟️source/🦀️.rs`, `impl<T: NativeReceive<DslValue>+Sync>`) over the state machine in `🫴️unique/🦀️.rs`. | The whole typed receiver for `ActorInput` is instantiated here. |
| `semio-plugin-actor-input-wire` 2200 MB, 448 s | Five hand-written parsers, all concrete, plus `📡️wire/🛬️decode.rs:9-19`: `close_step` and `close_owned_step` on the same generic source. | Those three 1-line functions instantiate the receiver a second time. The parsers are not the cost. |
| `semio-s-artifact-energy-model-snapshot-state` 2009 MB, 586 s | `…/📸️snapshot/🧳️state/🦀️.rs`: `records!` (line 19) emits 48 structs with 6 derives plus `direct_record!`; `state_group!` (line 478) 8 more. `🔺️diff/🦀️.rs:3` `state_patch!` invoked 46 times, each with 4 derives and 2 `protocol` macros. | Macro and derive expansion over about 100 types. A later carve: `🔺️diff` (patches) as its own crate. |
| `semio-framework-artifact-flow-flow-model` 1911 MB, 50 s | `…/📸️snapshot/🧱️document-model/🦀️.rs`: 12 types with up to 10 derives (`Widget`, line 245-248: ToValue, FromValue, CanonicalJsonTree, NativeReceive, DslEnum, DslReceiving, RetainedClone, RetireOwned; others add serde). | Derive volume. Short wall time, memory only. |
| `semio-framework-kernel` 1552 MB, 58 s | `🎠️kernel`: about 5200 lines, 81 `Serialize`/`Deserialize` derives beside 63 `ToValue`/`FromValue`, no `macro_rules!`. | Two codecs derived for the same types. |

## txt: the chain into release closures

`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/📦️packages/🦀️rust/Cargo.toml:25` is the only dependency edge (a normal dependency); `🔤️txt/🦀️.rs:13` and following re-export the public surface from it. Everything that depends on `semio-s-artifact-stdio-txt` gets it.

Removing it from the closure is not possible without removing production code. The stage renames it to `semio-s-artifact-stdio-txt-assembly` under `🔤️txt/🧩️assembly/`; test sources stay where they are, mounted under `cfg(test)`, test-only crates stay `dev-dependencies`. **Expected effect on memory and time: none.**

Found on the way:
- `…-txt-editor` and `…-txt-viewer` mount the same editor and viewer sources, have no dependents in `✏️s/Cargo.lock` and no telemetry sample. Orphan carve products. Using them from the assembly would not move the generic instantiation out of it, so they were left alone.
- 25 `semio-s-artifact-*-tests` packages in `✏️s/Cargo.lock` are depended on by other packages. The misnaming is likely systematic (only txt was read).

## actor-input: change and rebuild causes

Stage: the three close functions move from `wire` to `decoder`; `wire` loses `semio-framework-actor` and `…-pack-json-output-receiving`, `decoder` gains `semio-framework-actor`, `…-job-native-decode`, `semio-framework-value`. Same function bodies, no wire format change.

Estimate: `wire` falls by most of its 448 s and well below 1 GB; `decoder` stays near 475 s and may grow above 2.2 GB, because it now holds the close paths too. Measure both.

Why they rebuild: `wire` has 296 transitive path dependencies, `decoder` 281 (both through `semio-plugin-abi`; `wire` also through the `semio-framework` facade). By source mtime, 92 of the 296 changed since 21 December (the 205 dated 20 December look like a bulk sync, inferred), among them today `semio-os-spr`, `semio-framework-kernel(-history)`, `-replication`, `semio-ui-contract`, `-manifest-arg-schema`. Direct: `plugin-abi` and `semio-framework` 23 December, `value` 22 December. Neither crate's own source changed since 20 December. A smaller `ActorInput` owner crate, so that neither needs the facade, is the next step and was not designed.

## Coordination

- Claims: free, except `🌎️hub/Cargo.lock` held by `01a2b2a3-7ed6-76e2-be2c-e3db87beccc0`; it is in both stages.
- `lost-work-runtime-stage` edits `📥️input/🦀️.rs`; `common-batch-7-stage` edits `Cargo.lock`. A three-way merge of each against the actor stage has no conflict. Land the actor stage after them with `--rebase`.
- About 180 tracked nested `Cargo.lock` files list the actor-input crates and 108 the txt crate. Only the root, `✏️s`, `🌎️hub`, `🧰️framework` and txt locks are staged; refresh the others after landing.
- `📋️project.json`: the carve crates have none, so none was added.

## Before the first Cargo run

`lean-actor-input-stage` lies on `b7-source-stage` since 27 December, about 06:00. Its root `Cargo.lock` was made from an older version, and `🌎️hub/Cargo.lock` has moved on live: generate both again with `repo stage lock`, do not merge them. `lean-txt-tests-stage` gains nothing and is not submitted.

## To run once Cargo is allowed (not run)

```
repo stage cargo ~/.local/share/semio/lean-actor-input-stage --store=shared --configuration=prototype -- check -p semio-plugin-actor-input-wire -p semio-plugin-actor-input-decoder -p semio-plugin-actor-input --all-targets
repo stage cargo ~/.local/share/semio/lean-actor-input-stage --store=shared --configuration=prototype -- test -p semio-plugin-actor-input-wire -p semio-plugin-actor-input
repo stage cargo ~/.local/share/semio/lean-actor-input-stage --store=shared --configuration=release -- build -p semio-plugin-actor-input --target wasm32-wasip2
repo stage cargo ~/.local/share/semio/lean-txt-tests-stage --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.toml" -p semio-s-artifact-stdio-txt-assembly -p semio-s-artifact-stdio-txt --all-targets
repo stage cargo ~/.local/share/semio/lean-txt-tests-stage --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.toml" -p semio-s-artifact-stdio-txt-assembly -p semio-s-artifact-stdio-txt
```

`edit-lean-stages.py` in this folder wrote the stage contents.
