
## Outgoing set, refresh of ~05:00–05:40 (session publication-check, g1-m02; no restart, no kill, no tree-changing git)

The daemon is still the unsealed one of 09:33 yesterday (pid 58804): nothing has been published since 08:32. Stopgaps were still being removed while this ran, so this is not the final run.

### Run against 01:00

| | 01:00 | now (`🗑️generated/outgoing-0500.txt`, before the fixes below) |
|---|---|---|
| deletions | 3 | 9 |
| half-arrived | 23 | 28 (25 still so at ~05:30) |
| lacking theirs | 23 | 40 |
| no common version | 1 | 2 |

### Fixed

- **16 files were plain older published versions under a newer foreign head**; 15 now carry the head (checked: equal to it afterwards). 13 draw files and nothing else of that plugin: the pre-03:36 rollback was written again at 04:36 and its pins were dropped without the files going forward (g1-m10 03:26/03:38); they were neither in `rolled-back.json` nor in `restore-draw.json`, so `unbridge.sh` would not have touched them and they would have been published over g1-m10's split. Also `🎛️flow-play-app/🦀️.rs` (g1-m22 04:33) and `🚚️browser-frame-transport/📋️contract/🟦️.ts` (g1-m10 00:01). The 16th, `◻️2d/📝️text/🔤️font/🦀️.rs`, is on `unbridge.sh`'s list and was left to it.
- **DXF export**: `$EXTMIN`/`$EXTMAX` still written as `Double` + group codes while our importer and our test expect g1-m17's `DxfValue::Point` (03:04). Took m17's line.
- **Drawing export `Cargo.toml`**: the two `dwg-snapshot-objects` dependencies were gone while the DWG serializer uses them. Restored; our additions kept.
- **Unit cache `📜️core.ts`, `📜️script.ts`**: the `cause:` properties of the two `beyondHost` objects, present in the fleet's versions and the 04:03 commit, were missing here. Restored. The offload module of this tree declares no `cause` in that type: whoever owns the unit cache should check where the declaration is.

### Judged, nothing to change

- Deletions: the 8 brep-engine / mesh-document test files are removed on purpose by 3D patch `200-curve-tests-compile` (test crates g1-m20 had deleted on 12-14 and a 12-20 republish brought back). `archive-readback.rs` was deleted by g1-m21 at 04:58, fleet-wide.
- Already contained (textual difference only): `primitive-and-curve-constructors` (g1-m16's three curve functions are all here), `cargo-grant/🟦️.ts` (g1-m20 03:55, merge equals ours), DWG export and import and DXF import of the drawing (g1-m17; header extents and `Point` present, our axis design differs), GIS `drawing-bridge`.
- As settled on 12-22: the old re-announcements (2d test config, `policy.rs`, offload-grant, unit-cache key and admission tests, engine-unit, raster dwg, triangulation), the generation3d/brep rewrites, `observation-deadline.json`.

### Left, not ours

- `unbridge.sh` still has to restore `🔀️reconcile`, `🎛️retouch`, `🔤️font`, remove `🩹️heal`, `🫴️receiving` and the bridge manifests (dry run, 0 problems). The two raster `🌉️bridge` manifests in the half-arrived list are among them.
- Half-arrived besides those: files as received from other machines (raster, mcp, flow, renderer, hub and others). The two mcp `artifact-history` files were written by inbound applies at 05:01.

### Before the final run

- Heads move all the time: repeat `check-outgoing.py` (now about 13 minutes) after `unbridge.sh apply`, and `Cargo.lock` refresh.
- Queued 2D/3D patch folders change the outgoing set again.

## Flow and neural changes going out (flow-core, 07:34 on 23 December)

226 files under a `🌊️flow` or `🧠️neural` folder differ from the newest published head or have none (computed with `check-outgoing.py`'s own journal and candidate functions; nothing was written). The list is everything outgoing from this replica there, not only one session's work: the `head` column names whose version it replaces.

Not compiled at 07:34: the guest-turn loop and its laws under `🌊️flow/🧩️extensions/🕸️wasm` (written 07:16 to 07:23). The patches `flow-extensions-next/05`, `06` and `07` are not applied and are not in this list. Edits flow-core made outside these folders to keep the build compiling are in `flow-core-compile-fixes.md`.

### `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow` (3)

- changed: `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️flow-play-app/🦀️.rs` (head g1-m22 12-23 04:33)
- changed: `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📬️resolve/🧵️job.rs` (head g1-m22 12-22 23:16)
- changed: `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🧮️evaluation/📤️job.rs` (head g1-m22 12-23 04:25)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim` (3)

- changed: `🌐️translations/🔣️.json` (head g1-m22 12-22 16:28)
- changed: `🛠️operator/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 19:46)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list` (2)

- changed: `🌐️translations/🔣️.json` (head g1-m22 12-23 03:50)
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-23 03:50)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep` (113)

- changed: `⏳️staged/🦀️.rs` (head g1-m22 12-22 16:28)
- changed: `〰️analytic-curves/✂️split/🦀️.rs` (head g1-m04 12-20 12:15)
- new: `〰️analytic-curves/🎯️hit-points/🦀️.rs`
- new: `〰️analytic-curves/📣️notices/🦀️.rs`
- changed: `〰️analytic-curves/📦️packages/🦀️rust/Cargo.toml` (head g1-m04 12-20 11:34)
- new: `〰️analytic-curves/🔀️cuts/🦀️.rs`
- changed: `〰️analytic-curves/🔪️compound-cut/🦀️.rs` (head g1-m04 12-20 12:15)
- changed: `〰️analytic-curves/🦀️.rs` (head g1-m22 12-21 21:57)
- changed: `〰️analytic-curves/🧊️deconstruct/🦀️.rs` (head g1-m04 12-20 12:15)
- new: `〰️analytic-curves/🧭️distance-search/🦀️.rs`
- new: `〰️analytic-curves/🧮️kernel-adapter/🦀️.rs`
- new: `〰️analytic-curves/🧱️step-group/🦀️.rs`
- changed: `〰️analytic-curves/🧾️topology-output/🦀️.rs` (head g1-m04 12-20 12:15)
- changed: `〽️paths/🦀️.rs` (head g1-m22 12-23 00:31)
- new: `〽️paths/🧭️carriers/🦀️.rs`
- changed: `🌐️translations/🔣️.json` (head g1-m22 12-22 19:48)
- changed: `🏷️catalogue/🔣️.json` (head g1-m22 12-23 01:23)
- changed: `📏️measure-utilities-and-io/🦀️.rs` (head g1-m04 12-20 12:15)
- changed: `📐️tessellate/🦀️.rs` (head g1-m22 12-22 20:22)
- changed: `🔪️booleans-and-transforms/🦀️.rs` (head g1-m04 12-20 12:15)
- new: `🔪️booleans-and-transforms/🧪️tests/🔬️unit/🟦️.ts`
- new: `🔪️booleans-and-transforms/🧪️tests/🔬️unit/🦀️.rs`
- new: `🔪️booleans-and-transforms/🧪️tests/🧫️fixtures/pattern-count/🔣️.json`
- changed: `🔶️primitives-curves-surfaces-and-sweeps/🦀️.rs` (head g1-m04 12-20 12:15)
- new: `🕳️holes/🦀️.rs`
- new: `🛟️direct-route/➰️curves/🦀️.rs`
- new: `🛟️direct-route/📂️exchange/🦀️.rs`
- new: `🛟️direct-route/📏️measures/🦀️.rs`
- new: `🛟️direct-route/🔄️transforms/🦀️.rs`
- new: `🛟️direct-route/🦀️.rs`
- new: `🛟️direct-route/🧲️features/🦀️.rs`
- new: `🛟️direct-route/🧹️sweeps/🦀️.rs`
- changed: `🥽️mesh/📇️registration/🦀️.rs` (head g1-m22 12-23 00:34)
- changed: `🥽️mesh/🧮️operator-core/🦀️.rs` (head g1-m04 12-20 12:15)
- changed: `🦀️.rs` (head g1-m22 12-22 20:23)
- changed: `🧩️component/🔣️.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/iso-box-paid.rs` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/stepped-patterns.test.ts`
- changed: `🧪️tests/🔬️unit/↔️original-axial-solid-offset.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/✂️original-box-split.test.ts` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/✂️original-curve-edits.test.ts`
- changed: `🧪️tests/🔬️unit/✂️original-cylinder-split.test.ts` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/✂️original-oblique-box-split.test.ts` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/✂️original-sections.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🎯️original-line-conic.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🐚️original-cylinder-shell.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🐚️original-oriented-box-shell.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/📂️original-exchange.rs` (head g1-m22 12-21 21:57)
- changed: `🧪️tests/🔬️unit/📐️original-faces.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/📐️original-step-import.test.ts` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/📣️one-step-law.test.ts`
- new: `🧪️tests/🔬️unit/📣️retained-notices.rs`
- new: `🧪️tests/🔬️unit/📣️retained-notices.test.ts`
- new: `🧪️tests/🔬️unit/📣️wired-notices.rs`
- changed: `🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` (head g1-m04 12-20 11:34)
- changed: `🧪️tests/🔬️unit/🔀️original-skew-box-difference.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔀️original-skew-box-intersection.rs` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔀️retained-general-booleans.test.ts`
- changed: `🧪️tests/🔬️unit/🔗️original-booleans.rs` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔣️cancel-mid-kernel.json`
- changed: `🧪️tests/🔬️unit/🔣️circle-pair-intersections.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️coplanar-conic-intersections.json` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔣️corner-radii.json`
- changed: `🧪️tests/🔬️unit/🔣️deconstruct.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️line-conic-intersections.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️line-intersections.json` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔣️one-step-law.json`
- changed: `🧪️tests/🔬️unit/🔣️original-box-all-edge-chamfer.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-box-booleans.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-box-split.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-cone-split.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-cylinder-split.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-oblique-box-split.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️original-straight-sweeps.json` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔣️retained-general-booleans.json`
- new: `🧪️tests/🔬️unit/🔣️retained-notices.json`
- new: `🧪️tests/🔬️unit/🔣️route-curves.json`
- new: `🧪️tests/🔬️unit/🔣️route-exchange.json`
- new: `🧪️tests/🔬️unit/🔣️route-features.json`
- new: `🧪️tests/🔬️unit/🔣️route-measures.json`
- new: `🧪️tests/🔬️unit/🔣️route-stock.json`
- new: `🧪️tests/🔬️unit/🔣️route-sweeps.json`
- new: `🧪️tests/🔬️unit/🔣️route-transforms.json`
- changed: `🧪️tests/🔬️unit/🔣️spatial-circle-intersections.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️spatial-conic-intersections.json` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🔣️spline-plane-intersections.json` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🔣️stepped-exchange.json`
- new: `🧪️tests/🔬️unit/🔣️stepped-patterns.json`
- new: `🧪️tests/🔬️unit/🔣️wired-notices.json`
- new: `🧪️tests/🔬️unit/🛟️direct-route.rs`
- new: `🧪️tests/🔬️unit/🛟️direct-route.test.ts`
- changed: `🧪️tests/🔬️unit/🛤️original-straight-sweeps.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🛤️original-straight-sweeps.test.ts` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 19:48)
- changed: `🧪️tests/🔬️unit/🧊️original-solids.rs` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🧫️two-boxes.step`
- changed: `🧪️tests/🔬️unit/🧭️modelling.rs` (head g1-m22 12-23 00:32)
- changed: `🧪️tests/🔬️unit/🧭️original-queries.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🧰️original-oriented-finish.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🧰️original-support.rs` (head g1-m04 12-20 12:15)
- changed: `🧪️tests/🔬️unit/🧵️original-close.rs` (head g1-m04 12-20 12:15)
- new: `🧪️tests/🔬️unit/🧺️whole-ports.test.ts`
- new: `🧪️tests/🔬️unit/🪜️stepped-exchange.test.ts`
- new: `🧪️tests/🔬️unit/🪜️stepped-patterns.rs`
- changed: `🧪️tests/🧫️fixtures/🧭️modelling/🔣️.json` (head g1-m22 12-22 19:48)
- new: `🧪️tests/🧫️fixtures/🧺️whole-ports/🔣️.json`
- changed: `🧲️features-intersect-evaluate-and-topology/🦀️.rs` (head g1-m04 12-20 12:15)
- changed: `🧾️register-operators/📂️io-operators/🦀️.rs` (head g1-m22 12-22 15:59)
- changed: `🧾️register-operators/📐️measurement-utility-and-topology-operators/🦀️.rs` (head g1-m22 12-22 15:59)
- changed: `🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs` (head g1-m22 12-22 15:59)
- changed: `🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs` (head g1-m22 12-22 19:48)
- changed: `🧾️register-operators/🧭️modelling-operators/🦀️.rs` (head g1-m22 12-22 16:28)
- changed: `🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs` (head g1-m22 12-22 15:59)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary` (1)

- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 19:49)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text` (2)

- changed: `⏱️work/🦀️.rs` (head g1-m22 12-22 16:29)
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-23 04:09)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive` (1)

- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 19:48)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw` (20)

- new: `⏳️staged/🦀️.rs`
- new: `☝️direct/🦀️.rs`
- changed: `🌐️translations/🔣️.json` (head g1-m22 12-22 20:03)
- changed: `🎨️style/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `📐️geometry/🦀️.rs` (head g1-m22 12-22 20:03)
- changed: `📡️text/🦀️.rs` (head g1-m04 12-20 12:15)
- new: `📥️import/🦀️.rs`
- new: `📥️import/🧬️schema/🔣️.json`
- changed: `📦️packages/🦀️rust/Cargo.toml` (head g1-server 12-23 01:05)
- changed: `🔀️arrange/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🔍️inspect/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🔤️label/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🔷️shapes/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🛤️paths/🦀️.rs` (head g1-m22 12-23 00:29)
- changed: `🦀️.rs` (head g1-m22 12-23 04:08)
- changed: `🧪️tests/🔬️oracle/🟦️.ts` (head g1-m22 12-22 20:01)
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-23 00:29)
- new: `🧪️tests/🧫️fixtures/☝️direct/🔣️.json`
- changed: `🧪️tests/🧫️fixtures/🔣️.json` (head g1-m22 12-22 20:01)
- changed: `🧰️values/🦀️.rs` (head g1-m22 12-23 00:29)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic` (1)

- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-23 04:09)

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧪️tests` (1)

- new: `🚚️job-driver/🦀️.rs`

### `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math` (1)

- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 19:49)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌉️bridge` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 01:29)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs` (1)

- changed: `🦀️.rs` (head g1-m04 12-20 13:45)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 04:25)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🌉️json-bridge` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 20:28)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📨️scene-pages` (6)

- new: `🦀️.rs`
- new: `🧪️tests/📨️replies/🟦️.test.ts`
- new: `🧪️tests/🟦️.test.ts`
- new: `🧪️tests/🦀️.rs`
- new: `🧫️fixtures/📨️replies.json`
- new: `🧫️fixtures/🧬️.json`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔀️boolean` (1)

- new: `🦀️.rs`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read` (13)

- changed: `📝️text/🧪️tests/🦀️.rs` (head g1-m04 12-20 08:13)
- changed: `📝️text/🧬️schema/📡️transport.json` (head g1-m04 12-20 08:13)
- changed: `🔣️wire/🦀️.rs` (head g1-m04 12-20 13:12)
- changed: `🔣️wire/🧪️tests/🔣️.json` (head g1-m04 12-20 08:13)
- changed: `🔣️wire/🧪️tests/🔣️.schema.json` (head g1-m22 12-22 03:24)
- changed: `🔣️wire/🧪️tests/🦀️.rs` (head g1-m04 12-20 08:13)
- changed: `🔣️wire/🧬️schema/🔣️.json` (head g1-m04 12-20 08:13)
- changed: `🦀️.rs` (head g1-m04 12-20 13:45)
- changed: `🧪️tests/🔣️rectangle.json` (head g1-m04 12-20 13:12)
- changed: `🧪️tests/🔣️rectangle.schema.json` (head g1-m04 12-20 13:12)
- changed: `🧪️tests/🟦️rectangle.test.ts` (head g1-m04 12-20 13:12)
- changed: `🧪️tests/🦀️.rs` (head g1-m04 12-20 13:12)
- removed: `🧪️tests/🦀️rectangle.rs` (head g1-m04 12-20 13:12)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔣️rectangle-pack` (1)

- changed: `🦀️.rs` (head g1-m04 12-20 13:45)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🗄️store-and-geometry` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 20:23)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🚨️refusal` (1)

- new: `🦀️.rs`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 20:28)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests` (5)

- changed: `🔬️drawing-kernel/🦀️.rs` (head g1-m22 12-22 20:06)
- new: `🔬️geometry/🟦️.test.ts`
- new: `🔬️geometry/🦀️.rs`
- new: `🧫️fixtures/geometry.json`
- new: `🧫️fixtures/geometry.schema.json`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧭️kernel-types-and-path-segments` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 16:32)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧰️kernel-trait-and-engine` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 15:46)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧱️kernel-impl` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 16:32)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧾️svg-and-pdf-export` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 16:32)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⏱️eval-session` (3)

- changed: `🌡️baseline-tick-sync-and-eval-json/🦀️.rs` (head g1-m22 12-23 04:25)
- changed: `🔭️preview-tessellation-cancellation-and-status/🦀️.rs` (head g1-m22 12-22 21:26)
- changed: `🪆️cluster-levels/🦀️.rs` (head g1-m22 12-23 04:25)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/✏️host-authoring` (2)

- changed: `🗂️snapshot-catalogue-and-kind-infos/🦀️.rs` (head g1-m22 12-22 21:12)
- changed: `🪄️ghost-widget-and-widget-editing/🦀️.rs` (head g1-m22 12-22 20:20)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🌳️host-evaluation-history` (2)

- changed: `🗜️clusters/🦀️.rs` (head g1-m22 12-22 20:01)
- changed: `🧮️evaluation-steps-and-tree-building/🦀️.rs` (head g1-m22 12-23 04:24)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 01:29)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🔭️preview-status` (2)

- changed: `📦️packages/🦀️rust/Cargo.toml` (head g1-m04 12-20 08:13)
- changed: `🦀️.rs` (head g1-m04 12-20 13:45)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests` (2)

- new: `🔬️unit/🌊️evaluation-and-baseline-laws/🔢️port-count.json`
- changed: `🔬️unit/🌊️evaluation-and-baseline-laws/🦀️.rs` (head g1-m22 12-21 09:08)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 03:50)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧾️node-facts` (2)

- changed: `🏠️host-glue/🦀️.rs` (head g1-m22 12-23 03:54)
- changed: `🦀️.rs` (head g1-m22 12-23 03:41)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖼️preview/✏️drawing` (6)

- changed: `🦀️.rs` (head g1-m22 12-22 20:52)
- new: `🧪️tests/🔬️unit/🖼️scene-layers.test.ts`
- changed: `🧪️tests/🔬️unit/🦀️.rs` (head g1-m22 12-22 20:52)
- new: `🧪️tests/🔬️unit/🧺️evaluation-lists.test.ts`
- new: `🧪️tests/🧫️fixtures/🖼️scene-layers/🔣️.json`
- new: `🧪️tests/🧫️fixtures/🧺️evaluation-lists/🔣️.json`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 03:54)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗃️operators/✍️authoring` (1)

- changed: `🦀️.rs` (head g1-m22 12-22 16:30)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow` (2)

- changed: `🧬️schema/📸️snapshot/🗺️dag-node-conversion/🦀️.rs` (head g1-m22 12-23 01:29)
- changed: `🧬️schema/📸️snapshot/🧾️host/🦀️.rs` (head g1-m22 12-23 01:29)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm` (4)

- changed: `⏱️evaluation-jobs-and-cancellation/🦀️.rs` (head g1-m04 12-20 13:12)
- changed: `🎫️evaluate-request-admission-and-drive/🦀️.rs` (head g1-m22 12-22 20:21)
- changed: `📥️request/🦀️.rs` (head g1-m22 12-22 20:21)
- changed: `🧪️tests/🔬️unit/♻️evaluation-capacity.rs` (head g1-m22 12-22 20:22)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📔️registry` (2)

- new: `🛟️direct/🦀️.rs`
- changed: `🦀️.rs` (head g1-m22 12-23 00:36)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine` (1)

- changed: `🦀️.rs` (head g1-m22 12-23 04:28)

### `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧪️tests` (5)

- new: `🔬️unit/📣️notice-laws/🦀️.rs`
- new: `🔬️unit/🔌️item-port-laws/🦀️.rs`
- changed: `🔬️unit/🦀️.rs` (head g1-m04 12-20 12:38)
- new: `🧫️fixtures/📣️notices.json`
- new: `🧫️fixtures/🔌️item-ports.json`

### `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧱️model` (4)

- changed: `⚙️operator-record/🦀️.rs` (head g1-m22 12-23 03:41)
- new: `📣️notices/🦀️.rs`
- changed: `📦️packages/🦀️rust/Cargo.toml` (head g1-m04 12-20 12:40)
- changed: `🦀️.rs` (head g1-m22 12-23 00:50)

## Before the restart (~10:40; read only; no restart, nothing live changed)

**Verdict: not yet**, because (1) the `ArtifactDocumentPayload` stopgap and (2) two raster bridge crates with the hub lock naming them would go out, and (3) brep and hub are not yet green on one capture. With 1 and 2 done and the capture green: **can go**.

### What would go out: 3749 files (paths: `🗑️generated/publication-outgoing.json`)

stack A 765 · stack 413 9 · repairs and edits since 05:49 55 · earlier edits (12-22 and night) 272 · build tooling 64 · test browser cap 4 · Cargo locks 12 · ticket and repo files 2568.

`check-outgoing.py` now stays small (77 MB peak, 5 min, no git index): it walks the files written since the last own publish and reads the journals. 92 findings: 43 lacking lines, 6 without common version, 34 half-arrived, 9 deletions.

### Keep out (live, before the restart)

1. Payload stopgap, no user left: delete `🔌️plugin/💡️inference/📄️document-payload/`, the `pub use semio_plugin_extension::artifact_document_payload::ArtifactDocumentPayload;` line of `🔌️plugin/🦀️.rs` and the two lines (`#[path …]`, `pub mod artifact_document_payload;`) of `🧩️extension/🦀️.rs`. Each of the two files then equals its fleet head (g1-m21 06:25, g1-m22 12-22 20:21), so nothing of them goes out.
2. Raster bridges `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🌉️bridge/{…editor-assembly,…owned-map}` (no fleet file exists) and `🌎️hub/Cargo.lock`, which names them: `bash unbridge.sh apply` (runs one `cargo update`; dry run first). Publish **before** `start-build.sh`, which writes bridges again.
3. Held files: none. No `until-arrival.py`/`hold-version.py` runs; the renderer module and `📥️whole-pack.rs` arrived.
4. `🗑️generated`: ignored by `.gitignore`, none in the set.
5. `keep-framework-manifest.py` (still running): its changes are meant to stay (the two 3D companion crates stay out, with their 8 deleted files; diagnostic dependency in).

The other deletion (`flow/drawing/🔐️scene-read/🧪️tests/🦀️rectangle.rs`) is stack A's.

### Others' work

No outgoing file has a fleet version newer than our file, and none is a plain older copy. 27 files do not hold the other machine's latest lines literally; all were written here after theirs arrived. Where a whole function seemed missing it exists in other words (STEP wireframe writer, import size refusal, catalogue surfaces, node-graph refusals).

Not proven equal, owner to confirm (machine, time of their version):
- g1-m17 (12-22 23:49 to 12-23 03:05), 2D: drawing export/import dxf r12, dwg ac1024 (+ test), `📤️export/🦀️.rs`, gis `🖼️drawing-bridge` (own axis design)
- g1-m16 (21:02 to 21:59), 3D/stack A: STEP `📐️geometry/🦀️.rs` (16 of 20 lines) and `✍️writer` (8 of 11), `primitive-and-curve-constructors`, `🔁️transform`, brep engine test
- g1-m22 (16:32 to 12-23 03:54): flow drawing `kernel-impl` (code moved to `🔀️boolean`) and `svg-and-pdf-export`, `🗂️catalogue`, generation2d `node-graph-edit`, flow main config codec, list test, draw `🛤️paths`
- g1-m15 (23:19) and g1-m18 (17:28): kernel `media-jobs`, `notice-labels`, `history`, notices fixture
- g1-m20 (02:21, 09:08): unit cache `📜️core.ts`/`📜️script.ts`, `geometry-service`, brep evaluation (ours restores the dropped notices)
- g1-m14 (07:42): shell `settings-and-dock-persistence`

Inbound, not ours: 30 of the 34 half-arrived files (the other 4: 2 bridge manifests, `layout …/🧪️cases.rs`, actor `counters/🟦️.test.ts`, one missing file each; check the last two).

### Restart, with checks

Before:
1. `ls /Volumes/semio-store/v1/bootstrap/code/e13d499a*/sealed.json` (holds binary `fb1d489b`; present now).
2. `test ! -e .cache/f/boot/rebaseline.json` (absent now). No `repo replica run` by hand, no rebaseline or receive-only order.
3. `CHECK_OUTGOING_LIST=/tmp/out.txt python3 -I check-outgoing.py`: no `document-payload`, `🌉️bridge` in the list.
4. Note the head: `ls /Volumes/semio-store/v1/heads | grep g1-m02_` (now `g1-m02_121_988055_…`).

Restart: `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`

After:
- `tail -f ~/Library/Logs/semio-fleet-replica.log | grep -E 'sealed one|Published|held|rebaseline|blocked'`: a new `started` line, **no** `not a sealed one`, then `Published N change(s)`. Batches are up to 256 paths; the whole set takes many rounds.
- Within a minute of the first `Published`: the head file name changes, and the peers have read it: `python3 -I -c 'import json;[print(o,json.load(open(f"/Volumes/semio-store/v1/origins/{o}/attest.json"))["cursors"]["g1-m02"]) for o in ("g1-m10","g1-m16","g1-m22","g1-server")]'` beyond segment 121 / byte 988055.
- At the end: run the check again; look at `repo replica status` for conflicts.

If it does not publish:
- `not a sealed one` again (the seal read failed once more): kickstart again at once. While it stays unsealed, newer fleet versions replace our files that are older than them.
- sealed but no `Published` for 20 minutes (`no progress … lap publish`, seen on 12-22): leave it for one supervisor restart; if it repeats, stop trying and report. Do not use `replica confirm` unless status asks for own deletes, then report first.
- a breaker or `paused` line (many deletes): do not confirm blindly; report.

### Can the restart take incoming files over ours first? (from the source)

The new turn applies incoming before it publishes. Sealed and without rebaseline, `🛬️engine-follow/🦀️.rs` (about lines 440–490) does not overwrite an unpublished local edit: it merges (our bytes kept under `.cache/f/lost`) or holds the incoming one back and keeps ours; an incoming delete keeps an edited file. It replaces a local file only when its bytes are an already published older version (none in the set). Exceptions: an unsealed start (receive-only), and the register-lag guard, which orders the restore form itself (not the case now: 0.8 k queued of 1.29 M). The publish side can still let the head win for an edit based on an older version (bytes then in `lost`); that is why step 3 of "after" matters.

### Confirmations by the owners (10:24)

3D (stored versions of g1-m16 and g1-m20 diffed against ours, then read; nothing lost): STEP `📐️geometry` and `✍️writer` contained as the stepped write; brep engine test contained. Replaced on purpose: `primitive-and-curve-constructors` (repeated points count once with a notice, all-coincident still an error), `🔁️transform` (`transformed_over(map, extent)`), `geometry-service` and brep evaluation (named errors, migration kept).

2D (journal versions diffed and read): lost were the two `dwg-snapshot-objects` dependencies of the drawing export manifest (dropped by g1-m18 at 08:05 and 10:13, put back 10:30, guarded until publication) and g1-m17's framing by content in the DWG import (`dwg-import-unframed.patch`, applied 10:30). Contained: DXF export and import, DWG export, `📤️export`, flow drawing kernel-impl and svg-and-pdf-export, generation2d node-graph-edit, draw `🛤️paths`. Replaced on purpose: gis `🖼️drawing-bridge` (world files unmirrored through `encode_world_drawing`).

Flow core (journal versions compared and read; nothing lost): contained: `🗂️catalogue`, flow main config record, unit cache `📜️core.ts` and `📜️script.ts`, shell `settings-and-dock-persistence`. Replaced on purpose: flow main config codec and `🟦️.ts` (automation field, removed by g1-m22 itself), list test (shared `🚚️job-driver`), kernel `media-jobs`, `notice-labels`, `history`, notices fixture (texts name both sizes). Payload stopgap out, both edited files equal the fleet's newest. Layout `🧪️cases.rs` complete; actor `counters/🟦️.test.ts` import path corrected.
All 27 files are confirmed. Open before the restart: hub green on one capture; the drawing export manifest looked at once more.

3D on the deletions (13:47, store versions against tree and patches): none of the 68 deleted `.rs` has to come back; low shares are rewrites by named patches of stack A (161, 182, 183, 184) and `a1-test-repairs`, the eleven files with versions of g1-m16 and g1-m22 are moved with their lines. The two companion manifests stay out on purpose.

## Verdict and restart sequence for about 15:15 (written ~15:00; nothing restarted)

**GO**, once the capture preparation has finished writing locks.

State at 14:50 (`🗑️generated/outgoing-final.log`, list `outgoing-final-list.txt`): 3899 files go out. No plain older copy, none older than the author's newest version, none equal to a `🗑️generated/held` record, no `🗑️generated` file, secret scan without a hit (key patterns, private keys, the replica key). Since 13:42 the findings are unchanged except our `with_render_context` call in `🧭️interaction/🦀️.rs` (intended) and a ticket patch of g1-m20 that was arriving. 70 deletions: confirmed by 3D at 13:47. No `hold-version.py`/`until-arrival.py` runs; `keep-framework-manifest.py` and `keep-root-manifest.py` run and may stay.
Open, not blocking: the test mirror `flow … ✏️editor/🧪️tests/🔬️unit-2/…/🪞️mirror/🦀️.rs` names `🎛️patch-field-forms/🦀️.rs`, which is not here; `Cargo.lock` files are not compared (regenerate if a peer objects); two ticket logs of 13 and 5 MB go along.

All commands from `/Users/ueli/Documents/semio`.

**0. Before (stop if any line differs)**
```sh
pgrep -fl 'refresh-build-locks|prepare-capture|hold-version|until-arrival|start-build'   # read: nothing (locks finished, nothing held)
ls /Volumes/semio-store/v1/bootstrap/code/e13d499a*/sealed.json                          # read: the file is listed
ls .cache/f/boot/rebaseline.json                                                         # read: "No such file or directory"
ls /Volumes/semio-store/v1/heads | grep g1-m02_                                          # read: g1-m02_121_988055_… (note it)
ls "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🌉️bridge" "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/💡️inference/📄️document-payload"   # read: both missing
```

**1. Restart (once)**
```sh
date -u +%FT%TZ; launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica
```

**2. Within 2 minutes: did it start sealed?**
```sh
sleep 90; grep -E '"event":"(started|blocked|error)"|not a sealed one' ~/Library/Logs/semio-fleet-replica.log | tail -4; pgrep -fl 'repo replica run'
```
Read: a `started` line with a time after step 1 and a new pid. STOP and repeat step 1 once if `not a sealed one` follows step 1's time (while unsealed, newer fleet versions replace our older files). Unsealed twice: stop and report. No `started` after 5 minutes: report, start nothing by hand.

**3. Is it publishing?**
```sh
grep -E '"event":"(published|held-back|blocked|error)"|rebaseline|paused|no progress' ~/Library/Logs/semio-fleet-replica.log | tail -8
ls /Volumes/semio-store/v1/heads | grep g1-m02_
```
Read: `Published N change(s), M delete(s)` and a head name that changed. The first batches take minutes; repeat every 5. STOP and report on: `paused` / delete breaker (do not `confirm`; about 70 deletions are expected), `rebaseline`, or 20 minutes without any `Published` (`no progress … lap publish`: let the supervisor restart it once, not twice).

**4. Did others receive it? (about a minute after the first `Published`)**
```sh
python3 -I -c 'import json;[print(o,json.load(open(f"/Volumes/semio-store/v1/origins/{o}/attest.json"))["cursors"]["g1-m02"]) for o in ("g1-m10","g1-m16","g1-m22","g1-server")]'
```
Read: beyond `segment 121, bytes 988055`. STOP and report if unchanged 5 minutes after `Published`.

**5. Done, and nothing lost**
```sh
cd ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END" && python3 -I check-outgoing.py; cd /Users/ueli/Documents/semio
repo replica status | grep -E 'queued|overwritten|Waiting'
```
Read after `Published` lines stop (likely more than 20 minutes for 3899 files): the `outgoing` count near zero apart from files edited since, no `DELETION`. A file of ours that the head replaced is kept under `.cache/f/lost/`. Start the component build only after step 4 has passed.

## After the 15:02 restart (checked 15:12–15:22)

- Publishing works, the bulk has **not** begun: 51 changes and 67 deletes by 15:18.
- Why: publishing waits for the tree walk to have listed all paths (about 520 000; `🏃️daemon/🦀️.rs`, `walk_step` then chunks of 2000). The walk gets 50 ms per loop turn and turns take 14–30 s, spent in the publish lap on watcher-noticed paths. No `walk.progress` or `Walked` line yet. The "manifest is not verified" status is trust for build tools only; publishing does not wait for it.
- Estimate, not measured: a full walk cost 45–55 s before the restart, so hundreds of turns: one to three hours unless turns get shorter. A restart would start the walk again.
- `stale-base-write` (count 5, later 32) counts rounds, not files: one put without a base waits because a round spends at most 10 s on the committed history. Nothing to confirm; `held-puts.json` is absent now.
- One real case, repaired: `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`. g1-m01 published at 15:05 while our edit of 06:46 was unpublished; the daemon kept ours and put theirs under `.cache/f/lost/`. Three-way merge (their `playgroundClosureRootsV1` and our `holdOwnedRunSourceV1`); published.
- The other new `lost` entry (flow brep `Cargo.lock`, g1-m22) equals the live file.
- The daemon re-verifies the 9.2 GB `.git` pack `f7b792…` in small steps (same size as g1-server's publication of 12-18).
- No pause, no breaker.
- Until the walk is through: after each `.lost.json` under `.cache/f/lost/` check whether it names a file of ours, and merge as above; at the end run `check-outgoing.py`.

## After the 15:23 touch burst (checked 15:47–15:52)

- "DELETION" of freshly delivered files is harmless: 165 files put by others since 15:00 were absent, none deleted by us after their put. 135 were not yet read from the journals, 26 read but not applied (queue 68; register 414 808 of 414 840 expected rows). A delete needs a live register row equal to the manifest (`publish/🦀️.rs`, `manifest_queued`).
- Code files (1308): 722 published, 7 published with a newer foreign head queued, 51 already equal, 24 gone here, 504 pending (500 new files, 4 differing from g1-m16/g1-m22 heads). All 499 logged are `held-back`; inferred cause: each new file needs a committed-history check that times out or exceeds 64 per round (`stale-base-write`, count 43; rounds, not files). The "older than this moment" lines concern files repeating earlier fleet content only.
- Loop turns: 351 s then 424 s, almost all in publish. Walk: 50 ms per turn, no progress line since the restart; it will not finish in useful time.
- Ticket files (2591): do not touch now; all are new, take the same check and would delay the 500 code files. Later: portions of about 50, only once turns are under a minute.
- 48 of our 67 deletes were put back (g1-m21 42, g1-m16 6; 47 exist here again). 3D should decide before building on those trees.
- No pause or breaker; no new `lost` entry since 15:12; incoming queue 68.

## Slow turns and the 500 new files (15:53–16:00)

**The running binary (21 December) is behind the source.** In the last commit of its date (`d9a463`, `🔄️engine-refresh/📮️publish`):
- every changed file is stored as a blob **before** the base-less check, and `store_blob` stages and unlinks a temporary file even when the blob exists (files under the large-blob size);
- rounds are not sliced;
- every file without a manifest entry waits for one `git log` over the whole history with a 10 s limit (`committed_paths`), and is retried if it times out. Measured here: 24 s for `HEAD` alone at load 5.

So the 500 pending new code files will **not** be through at 16:30, and probably not at all with this binary while the machine is busy: their number was 500 at 15:49 and at 15:55. Modified files (with a base) go out. A restart would not help.

**The source already has the repair** (commit `fc3819`, 12-23 04:03, not ours): storing after admission, local hash before any write, the history question limited to the round's paths, rounds of 256 paths in 2 s slices (`publish-window.json`). No source change was made here and no law added.

**How it gets out** (fleet release, not a step of this Mac's session): a release build of the native `repo` from the current source for `darwin-aarch64` is installed on the machine that publishes releases (g1-server so far), which puts it under `<store>/v1/native/<target>/` with its sealed code snapshot and promotes it. The daemons take a promoted record over by themselves (looked for every 5 minutes) and restart; no hand restart. Before that restart: check that the snapshot holds the binary (else it starts receive-only). The build of `be2ef157` (12-22) is withdrawn and will not be taken.

Until then other machines have our changed files without the 500 new ones, so their builds of these crates fail.

## Evening (17:55–18:36)

- Diverged code files settled: kernel `📜️history` and `🏷️notice-labels` merged with g1-m14 (their `history.redo-not-shown`, our fuller `file-import.size`); untouched `Cargo.lock` files fast-forwarded; root `Cargo.toml` left (g1-m17's newer one names `🫙️blob-port`, not yet here); the sync `📥️lifted` manifest is g1-m21's again, as new content (their bytes alone are held as "earlier" than our stand-in).
- Ticket files: `publish-portions.py` with `publish-quiet.py`. The query succeeds in some turns (207 of 2591 equal by 18:27); publications of the hot set are not logged as `Published`, so count with the journals. Turns took 4–9 minutes.
- **18:32 restart came up unsealed** (receive-only) until the next one at 18:35, which is sealed. In that window the two merged kernel files were replaced by g1-m14's version; both restored from `.cache/f/lost`. The other replaced entries held nothing unpublished of ours.
- **Portions paused** (queued puts grow the daemon) at 1000 of 2582 handed over, until the build has passed describe. Resume: `python3 -I publish-portions.py 🗑️generated/ticket-pending.txt 250 1000`.
