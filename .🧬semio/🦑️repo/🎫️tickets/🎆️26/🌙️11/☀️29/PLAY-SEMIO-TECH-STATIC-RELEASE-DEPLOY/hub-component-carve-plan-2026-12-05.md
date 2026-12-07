# Hub WASI Component Carve Plan for the 16 GB Worker (2026-12-05)

Status: STATIC DESIGN. Only file reads and python counting over saved JSON/TOML ran. No cargo, no build, no git write, no source edit. Goal: every final link of `semio_hub_stdio_component`, `semio_hub_stdio_office`, `semio_hub_stdio`, `semio_hub_process_component`, `semio_hub_cad_component`, `semio_hub_raster_component` under the 16g class `finalMegabytes` 4096 (library 1536).

## 0. Verdict

1. The measured peaks in `unitCeiling.carving` date from 2026-11-25 (commit 9b948fc54a42), thin LTO, before lean-by-default and before the Stdio owner split (stdio-text and later). Treat all six numbers as upper bounds.
2. External crates are not the problem: each component closure has only 7 to 8 registry units. The closure is in-repo: a framework floor of 480 units (identical in all 47 roots) plus the family part.
3. The family part is dominated by two couplings, not by LTO or enum width:
   - the `SemioMembers` roster in `semio-s-artifact-stdio-semio` (157 to 162 units, linked by 20 of 47 roots, 124 to 171 units each);
   - the format crates `semio-s-artifact-stdio-*` linked by the composition root (stdio base: 38 formats with full runtime declarations; cad, raster, process: their IO crates).
4. After lean (already landed) the expected peaks are 3.8 to 5.3 GiB for stdio, 2.9 to 5.1 for process, 3.1 to 4.6 for cad, 3.0 to 3.5 for raster (model range below). Stdio and process (and probably cad) still need a carve; raster probably passes on lean alone. The carve for all of them is the same shape: remove the format and member closure from the composition root.
5. Best plan: S1 (Stdio hosted-runtime for every artifact, 1109 to about 516 units), then M (per-consumer member rosters, 120 to 170 units in 20 components), then F (format IO behind the host media port, 110 to 195 units in cad, raster, process). Details and ranking in section 5.

## 1. Data and method

- Unit graph: `🗑️generated/wXs-disk-replay/l/unit-graph-release-00.json` (Dec 2, thin pass, `wasm32-wasip2`, 4111 units, 47 cdylib roots, `opt_level s`, 16 CGU, `debuginfo 0`, `strip symbols`, `lto thin`). Counts below are compile units (wasm target, build mode, no build scripts) reachable from each root. Host proc-macro and build-script units (226 to 235 per root) are excluded, they are not part of the wasm link.
- Manifest reading: `🌎️hub/Cargo.toml` plus each component and hub crate manifest (production tables only). It agrees in order with the unit graph (stdio 986 workspace crates, cad 660, raster 724, process 636, office 570) and was used only to read what each root links directly. The per-root unit counts of the unit graph are authoritative.
- Staleness: the graph predates Dec 2 landings. Recount after the release with a fresh `--unit-graph` capture (independent oracle, see section 6).
- Peak model. No lean WASI final measurement exists yet (`.cache/b/r/m/components/build-telemetry` holds only browser lean rows: puzzle cdylib 3658 MiB lean versus 6536 thin). Two bracketing models, both computed from the unit counts:
  - A (scaled): lean = 0.57 x measured thin peak, per unit rate kept. Basis: browser thin to lean ratios Flow 0.63, Surface 0.48, Editor 0.45, NodeGraph 0.71, Puzzle 0.56.
  - B (link-only): 3.19 MiB per unit (puzzle lean 3658 MiB over 1146 wasip2 units) plus 300 MiB for own rustc codegen of the root.
  Report each estimate as B to A. The first lean pass of the release will produce real rows; use them to pick the model before landing anything beyond S1 (section 6).

## 2. What dominates each final link

Closure (wasm compile units, thin graph of Dec 2) and the breakdown of the units by owner:

| Root | Units | Framework floor | Stdio formats and semio | Own family | Registry | App-enum leaves |
|---|---:|---:|---:|---:|---:|---:|
| stdio component | 1109 | 521 (+1 pkg) | 576 (semio 157, pdf 88, gltf 42, dwg 27, docx 12, step 12, svg 11, xlsx 11, png 10, pptx 10, xml 10 ...) | 5 | 8 | 2 (md editor, viewer) |
| stdio office component | 558 | 467 | 74 (docx 12, xlsx 11, pptx 10, xml 10, zip 8, deflate 7, binary 5, idml 4, txt 2) | 2 | 7 | 20 (4 libs x 3 variants x 2 roles, `recursion_limit 512`) |
| process component | 807 | 518 | 268 (semio 157, gltf 42, step 12, json 7, obj 6, stl 6, txt 6, binary 5) | 24 (process3d 20, hub 4) | 8 | 2 |
| cad component | 876 | 518 | 322 (semio 161, dwg 32, gltf 13, step 12, png 10, xml 10, zip 8, deflate 7 ...) | 40 (cad 36, hub 4) | 8 | 2 |
| raster component | 843 | 502 | 310 (semio 162, dwg 34, svg 11, png 10, xml 10, gif 9, bmp 8, dxf 8, tiff 8, zip 8 ...) | 25 (raster 21, hub 4) | 7 | 2 |

Per candidate cause:

| Cause | Evidence | Verdict |
|---|---|---|
| LTO setting | thin in the Dec 2 graph for all 47 roots. Release WASI now links lean (`componentLinks.release.default = lean`, `regular-wasi-lean-2026-12-04.md`). Policy actions `thin-lto-closure` (cad, process) and the cold forecast of 6 GiB were the LTO import and merge over a 800 to 900 unit closure | Fixed in principle. Expect a 30 to 55 percent cut (A). Not enough alone for stdio and process |
| Codegen and debug info | `debuginfo 0`, `strip symbols`, `opt s`, 16 CGU in every row; panic `unwind`; incremental off | Not a driver. No knob left except `wasm-ld --threads=1` (unverified, small) |
| Closure size | 807 to 1109 units; floor 480 is common to all 47 roots; the media component (516 units) is the smallest and sits under 2.5 GiB even thin | Dominant. Everything above about 560 units is family closure |
| Generic instantiation in the composition root | `plugin_exports!` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs` lines 545 to 597) puts `PluginRuntime<$app>` and `describe_plugin` into the cdylib on p2. About 9,950 lines in 39 files are generic over `PA: PluginApp`; `PluginApp` has 164 fns. This is a constant per root (about the same in all 47), so it cannot explain the 4.2 versus under 2.5 GiB spread between office and media | Constant; matters only for the rustc half of the unit. Erasing it (option P) benefits all 47 but is not the lever for these six |
| App enum width (`dyn_enum_close!`) | 2 leaves for stdio base, process, cad, raster; 20 leaves for office; 36 or more for stdio-semio | Only the office rlib (`semio_hub_stdio_office`, 9288 MiB, `split-app-fleet`) and stdio-semio. Not the driver for the four others |
| Member generics | `OriginalVcsApp<EditorApp<..>, SemioMembers>` (`🖨️raster/🦀️.rs`, process and cad apps) instantiates the VCS app machinery over the 18-variant `SemioMembers` roster. The process editor app (1900 MiB), viewer app (1642), cad editor app (1674), viewer app (1574) and cad lib (1581) exceed the library ceiling 1536 for this reason | Real second cost of the semio coupling: link closure plus library units |

Why the numbers differ in "why" per component:
- `semio_hub_stdio_component`, `semio_hub_stdio` (rlib): `plugin()` in `🗄️stdio/🔌️plugin/🦀️.rs` builds `selected_registry()` and `AssemblyPlan::apply`. The generated `🤖️generated/🧩️composition/🦀️.rs` lists 40 `contribution()` calls; 38 of them go through `runtime_assembly(...)`, which builds the full `ArtifactDeclaration` (codecs, composers, languages, inferences, snapshot and mutation types). Only `ifc` and `semio` use `definition_only_assembly` (`selected_runtime_hosts = [(ifc, stdio-bim), (semio, stdio-semio)]`). So the one "base" component links the complete runtime of 38 formats while the 10 extension components link it again with their apps (office re-registers docx, pptx, xlsx, idml through `host_artifact`). The `semio_hub_stdio` rlib 8953 MiB is the pre-split app fleet (now two md leaves) and is stale.
- `semio_hub_stdio_office` (9288, rlib, 2026-11-25): app fleet of 20 leaves times 164 dispatch methods and 24 `registered::<..>` generics. The component itself measured 4231 (about 2.4 GiB lean by A, 2.1 by B). Re-measure after lean; the rlib is the open question.
- `semio_hub_process_component`, `semio_hub_cad_component`: 807 and 876 units thin LTO import; closure holds the semio roster (157 and 161 units) and format IO (gltf, step, obj, stl, json in process3d-io; dwg, obj, step, stl in cad-io).
- `semio_hub_raster_component`: `semio-hub-raster` links bmp, dwg, gif, jpg, json, png, svg, tiff and the semio aggregator directly (`📦️packages/🦀️rust/Cargo.toml`); `serial-backend` action means the wasm-ld backend, not LTO.

What Play loads: the plugin catalog (`✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json`, 74 rows) activates by `on-artifact-kind:<kind>`; one component per opened kind plus its `dependsOn` (every stdio family depends on `stdio`). So the base `stdio` component is loaded at runtime for any stdio document, which makes its size a load-time cost as well as a link cost. Note the generated catalog is stale: it still lists seven kinds on `stdio` and has no `stdio-text` row, while the source (`🧩️extensions/🔤️text/🦀️.rs`) already activates txt, xml, json, csv, tsv, html there.

## 3. Estimated peaks (MiB, lean, B to A model)

| Component | Measured thin (11-25) | Lean now | After S1 | After M | After M + F |
|---|---:|---:|---:|---:|---:|
| stdio component | 9306 | 3840 to 5300 (1109 units) | 1950 to 2470 (516 units) | n/a (aggregator gone) | n/a |
| stdio office component | 4231 | 2080 to 2410 (558 units) | same | same | same |
| process component | 8944 | 2880 to 5100 (807) | n/a | 2450 to 4260 (675) | 2150 to 3650 (580) |
| cad component | 8036 | 3100 to 4580 (876) | n/a | 2700 to 3930 (752) | 2240 to 3170 (608) |
| raster component | 6062 | 2990 to 3450 (843) | n/a | 2500 to 2830 (689) | 2060 to 2270 (553) |

Reading: with the pessimistic model A the stdio base (5300) and process (5100 lean, 4260 after M) and cad (4580 lean, 3930 after M) are over or at the 4096 line; raster is fine from lean on. All three sub-4096 targets after M + F hold under both models. Unmeasured and at risk in the same family: `semio_hub_stdio_semio_component` (1073 units, 36 or more leaves, no carving row yet; 3700 to 4300), puzzle 1146, procedural 1016 (measured 4553 thin, no semio cut possible, 1016 units unchanged), trinity 945, bim 939.

## 4. Options

### S1. Stdio hosted runtime for every artifact (base becomes schema plus markdown)
Design (schema-first, precedents exist): generalize the `runtime_hosts` lane that already carries `ifc` and `semio` to all 38 non-markdown artifacts. The base `stdio` publishes only the artifact definition (schema JSON, formats, kind id) for each artifact and the existing catalog commitment; each family component (text, binary, image, media, mesh, cad, office, pdf, bim, semio) owns the runtime declaration, native codecs and apps for its own artifacts. The composition owner schema (`🧩️composition/🔣️.json`, `semio.stdio.composition-owners/v1`) already knows owners and app libraries; it gains an explicit artifact list per owner, from which the generator derives `selected_runtime_hosts`.
- Closure effect (unit graph, cutting the catalog and keeping only md plus the projection and contract): 1109 to 516 units (-593, -53 percent); remaining groups: framework 467, stdio contract 13, md 6, hub apps 4, registry 7. The base then sits at about the size of the office component.
- Peak effect: about 1.6 to 2.8 GiB saved on the worst final in the repo; lean estimate 1.95 to 2.5 GiB.
- Also fixes the duplicated linking of the same artifact runtime in the base and in each family component, and shrinks the component every stdio document loads first.
- Risk: medium. The hosted lane is proven for two artifacts. New: (a) per-artifact definition-only crates or an embedded schema bundle (the ifc crate `🏗️ifc/🦀️.rs` is the template: 22 lines, depends only on `semio-plugin` and `semio-s-artifact-stdio-contract`; the heavy definition now sits inside each artifact's `-tests` crate, e.g. `semio_s_artifact_stdio_png_tests::definition`); (b) `AssemblyPlan::new` asserts factory and receipt bijection over the registry; with hosts it must assert it per host (`expected_hosted_artifact_catalog_contribution`, `validate_hosted_artifact_catalog_contributions` already exist); (c) schemas with codec claims but without executables must be accepted for hosted artifacts (semio is the live precedent; confirm with the exact png and docx schemas).

Rust and generator changes:
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts` (46 KB generator) and `🛠️prepare/🟦️.ts`: emit `definition_only_assembly` plus the owner map into `🤖️generated/🧩️composition/🦀️.rs`; keep `selected_runtime_contributions` (host-native only, `cfg(not(wasm32))`) unchanged.
- `🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml`: move the 38 artifact dependencies under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` (ifc-catalog and semio-catalog already are) and depend on definition crates on wasm.
- `🗄️stdio/🔌️plugin/🦀️.rs` stays (md only). Each `🧩️extensions/<family>/🦀️.rs` registers its artifacts via `host_artifact(...)` (office does; text, image, mesh, media, binary, cad, pdf must be checked) and publishes the hosted catalog commitment.
- Artifact crates: new `…-definition` lib per format (or generated embedded JSON in the catalog crate).

TypeScript, registry and loader changes:
- `🧩️composition/🔣️.json` + `🧬️schema` + `📋️contract` + `🧪️tests/🪪️owner-pairs/🔣️.json`: owner-to-artifact assignment (schema field), validator that every artifact has exactly one runtime host.
- `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` and the registry copies (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🤖️generated/🔌️plugins.json`, `🗂️sources.json`, `🧩️plugins/🟦️.ts`): regenerate; base activation shrinks to md, kinds move to their families (already true for text per source). Also fixes the stale seven-kind row.
- `🔎️discovery/🟦️.ts` lines 223 to 250 strip `on-artifact-kind` rows shared with a transitive `dependsOn`: verify no kind is stripped from both base and family during the transition (both would lose the activation).
- Publication and native catalog: `🗄️stdio/📇️publication/` (`📜️native-catalog.json`, `♻️native-receipt`, `✅️trusted-stdio-catalog`), `📜️native-codec-factories.json`: receipts per host component instead of one monolith; `validate_native_codec_artifact_kinds` today requires the base descriptor to equal the complete native catalog.
- Tests and fixtures: `🗄️stdio/🧪️tests/{🚢️shipped-fleet,✏️editor-catalog,🧭️format-resolution,🧩️component-assembly,📇️native-openable-provider}`, `🌎️hub/🧪️tests/🚪️io-matrix/*`.
- Admission policy `unitCeiling.carving`: remove `semio_hub_stdio`, `semio_hub_stdio_component` rows after re-measure; no new component, so no change to `📋️build-owners.json` and the lean roster.

### M. Per-consumer member rosters instead of `SemioMembers` (cross-cutting)
Design: `SemioMembers` is the closed roster of 18 Semio subsets defined in the aggregator `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🦀️.rs` (line 154, `space_member_groups!`); the aggregator crate also drags the editors, viewers, mutations of all 18 subsets (157 to 162 units). Consumers actually need very few members (boundary edges from the unit graph): raster needs only `semio-image`, process needs `brep`, `flow` and base (plus `model`), cad needs `model`, `brep`, `mesh`, `drawing`. Each consumer defines its own roster with `space_member_groups!` over only those `-member` crates (a member crate itself costs 1 unit; its subset schema crates are already in the consumer closure) and stops depending on the aggregator. The aggregator stays only in the `stdio-semio` component (and the host).
- Closure effect (cut of `semio-s-artifact-stdio-semio`, graph measured): raster 843 to 689, process 807 to 675, cad 876 to 752, stdio base 1109 to 949, flow 826 to 675, energy 861 to 690, forms 863 to 694, writer 860 to 700, mathematical 705 to 536, architect 750 to 581, dag, trinity, sequence, playbook, reasoning, animate, imperative, sourcing, puzzle (-96). 20 of 47 roots, each 96 to 171 units (-15 to -20 percent).
- Library effect: the process, cad, raster editor and viewer app units (1574 to 1900 MiB, over the 1536 library ceiling) instantiate `VcsArtifactApp` over 18 members; a 1 to 4 member roster shrinks them by the same factor (estimate, unmeasured).
- Risk: medium. Behavior question: what happens when a document references a member outside the consumer roster. Design: typed refusal at open, and the host routes the member document to the `stdio-semio` component (already `dependsOn stdio`; its activation `s.stdio.semio` exists). That open path (`MemberFactory::open`) needs one decision and a language-agnostic test. No new components, no registry change.
- Changes: `🌎️hub/🧩️compositions/🖨️raster/🦀️.rs` (`OriginalVcsApp<.., SemioMembers>`), `🖨️raster/🗃️apps/{✏️raster-editor,👁️raster-viewer}`, cad and process app crates, the editor/viewer/io crates under `✏️s/🔌️plugins/{🖨️raster,📐️cad,🏭️process}/🗿️artifacts/*` that name `SemioMembers`; Cargo manifests of those crates (drop `semio-s-artifact-stdio-semio`); dependency boundary file `🔒️dependencies.json`.
- TypeScript: none beyond fixtures; add a roster-closure law test (language-agnostic JSON table consumer to allowed members, third-party oracle: `cargo tree -e normal -i` or `--unit-graph` diff, after the release).

### F. Format IO behind the host media port (cad, raster, process)
Design: the three components decode and encode foreign formats by linking format crates (process3d-io: gltf, step, obj, stl, json; cad-io: dwg, step, obj, stl, semio-mesh; raster-io: png, jpg, gif, bmp, tiff, svg, dxf, dwg, json). The cad component already uses `HostMediaHandlerDeclaration::mesh_import("s.cad.host-media.mesh-import", ..)`. Generalize: the component declares required import and export capabilities (typed kind to kind conversion, `consumes = ["stdio.<family>"]` in the component metadata as `cad.computer` does now) and the host routes the conversion to the stdio family component that owns the codec.
- Closure effect (measured by cutting all `semio-s-artifact-stdio-*` format crates except the semio leaf subsets): process 675 to 580 (-95), cad 752 to 608 (-144), raster 689 to 553 (-136). Lower bounds for the cut; real gain depends on how much conversion can move.
- Risk: medium to high. New cross-component call contract with cancellation, progress and bounded demand (CLAUDE.md), format-specific behavior in the host, extra component load per import. Needs the existing format-resolution path as oracle.
- Changes: new capability ids in the plugin schema (`🔌️plugin/🧬️schema`), `consumes` rows in the three component manifests, `🔎️discovery/🟦️.ts` consumer resolution, host router in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host`, generated catalog regeneration, `🌎️hub/🧪️tests/🚪️io-matrix`. Raster's `🎟️native-policy` (`fixture.json`, `🔣️.json`) must be re-checked because it launches natives with these formats.

### O. Office per-format components (docx, pptx, xlsx, idml)
Design: split `🧩️extensions/💼️office` (20 app leaves, rlib `semio_hub_stdio_office` 9288 MiB, the component 4231 MiB) into four components with 6, 6, 6, 2 leaves. The closure per component does not shrink (floor 480 dominates); the gain is enum width (164 methods x 20 leaves to at most 6), the `registered::<..>` builder generics and the hub rlib unit.
- Needed only if the re-measured rlib or component stays above its budget after lean. The component is estimated at 2.1 to 2.4 GiB lean.
- Changes: four new `🧩️component` crates, `🌎️hub/Cargo.toml` members, `🧩️composition/🔣️.json` owners (4), `📋️build-owners.json`, `🔌️plugins.json` regeneration, playground rows and ports (react 6266 to 6271, wgpu 6366 to 6371 and the following), `📕️stdio-xlsx` variant fixtures, `🌎️hub/🧪️tests/🚪️io-matrix/🧪️xlsx-package.test.ts`, `📦️deployment/🛣️routes.json`, admission policy rows. No lean roster edit (default lean).

### P. Erased `PluginRuntime` core (framework-wide, all 47 roots)
Design: make `PluginRuntime<PA>` and the 39 generic files a single non-generic implementation over `Box<dyn ErasedPluginApp>` in the plugin rlib, compiled once and linked by all roots; `plugin_exports!` then emits no generic instantiation in the cdylib.
- Effect: only the rustc half of the cdylib unit and compile time for 47 roots (about 9,950 lines of generics re-instantiated 47 times); link memory unchanged. Unmeasured.
- Risk: high (framework hot path, dyn dispatch per turn, bounded-demand contracts in `PluginApp`). Defer until a lean run shows the rustc half is a peak (a lean root with a small closure peaking above the link model would show it).

### Rejected or neutral
- Editor/viewer split per artifact: closure change 1 unit (process 807 to 806, cad and raster the same). The two roles share the whole closure. Do not build.
- Thin LTO for the 16g class: only as a separate 32g class lane for size experiments; keep `componentLinks.release.thin = []`.
- Per-artifact lazy browser modules (puzzle item 2 of `puzzle-component-carve-2026-12-04.md`): browser lane only; not applicable to the WASI roots.

## 5. Ranking (expected peak reduction versus implementation risk)

| Rank | Option | Targets | Units saved | Peak saved (B to A, MiB) | Risk | Blocks 4096? |
|---|---|---|---|---|---|---|
| 1 | S1 stdio hosted runtime | stdio, stdio-office (rlib duplicates), and every stdio load | 593 (stdio) | 1900 to 2830 | medium (precedent) | decides stdio |
| 2 | M member rosters | 20 roots; process, cad, raster, stdio-like (flow, energy, forms, ...) | 120 to 171 each | process 430 to 840, cad 400 to 650, raster 490 to 620 | medium (open-outside-roster semantics) | decides process and cad together with F |
| 3 | F format IO behind host media | cad, raster, process | 95 to 144 more | process 300 to 600, cad 450 to 760, raster 440 to 560 | medium to high (new contract) | decides cad, process if M alone is not enough |
| 4 | O office per format | office rlib and component | no closure change | rlib unknown (9288 stale) | medium (many registry touchpoints) | only if re-measured red |
| 5 | P erased plugin runtime | 47 roots | no closure change | rustc half only, unknown | high | no |

Order of work: S1 first (largest single reduction, existing lane); M second (shared by 20 roots, no registry change, also lowers library units); F only if the lean measurements of process and cad stay above about 3.5 GiB after M. Re-measure raster once on lean before touching it; every model puts it under 4096 after lean alone.

## 6. Validation and gates

1. Before landing S1, M or F, use the real lean rows of the release (units.jsonl `wasm32-wasip2 ... cdylib` keys; none exist today) to choose model A or B per component. If B holds (3.2 MiB per unit), only stdio and stdio-semio need a carve.
2. Language-agnostic oracle: a JSON table `component -> expected closure units` checked by two independent implementations: cargo `--unit-graph` of the selected package (Rust-side) and a python/TS reader of the same graph (the analysis in this note). Assert the families never link an artifact outside their owner.
3. Required tests per option: owner-to-artifact uniqueness (S1), descriptor commitment per host (`validate_hosted_artifact_catalog_contributions`), roster refusal and member routing (M), conversion parity of the host media port against the in-component codec for a fixture per format (F).
4. Gates: `repo stage typecheck`, `repo stage test`, `repo limits` on changed paths (paths here stay far under 256 characters), `repo stage cargo ... build -p <component> --target wasm32-wasip2 --configuration=release` measured one crate at a time, never beside a release compile.
5. After each landing, replace the matching `unitCeiling.carving` rows (11-25 numbers) with the new measurements and only then consider flipping `enforcement` from `report` to `fail`.

## 7. Open points

- The measured 9306, 9288 and 8953 are rlib or pre-split values; the audit keys them to the component names but `semio_hub_stdio` and `semio_hub_stdio_office` are the hub rlibs. Re-measure the rlib units separately from the cdylibs.
- `semio_hub_stdio_semio_component` (1073 units) and puzzle (1146) are the next largest closures; stdio-semio needs its own split by subset family once the stdio base is carved (36 or more enum leaves, 18 member crates).
- Real Play wasm sizes per component were not available in `.cache`; load-time benefit of S1 is therefore argued from closure only.
- Files used: `🌎️hub/🧩️compositions/{🗄️stdio,🏭️process,📐️cad,🖨️raster}`, `🗄️stdio/🤖️generated/🧩️composition/🦀️.rs`, `🗄️stdio/🔌️plugin/📇️catalog/🦀️.rs`, `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/🦀️.rs`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/{🧿️semio,🏗️ifc,📷️png}`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs`, the admission policy schema, the Dec 2 unit graph and the four prior notes named in the request.
