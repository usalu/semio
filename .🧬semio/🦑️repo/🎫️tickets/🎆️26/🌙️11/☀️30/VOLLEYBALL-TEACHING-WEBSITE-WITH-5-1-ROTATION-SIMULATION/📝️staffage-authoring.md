# 📝️ Staffage Authoring: Adding a Handcrafted Asset

Read-only research for the volleyball assets (volleyball-player, beach-volleyball-player, volleyball, beach-volleyball, volleyball-net-system, volleyball-court, beach-volleyball-court). Paths are relative to `S` = `/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage`, the catalog is `S/🗂️catalog`, the schema is `S/🧬️schema`.

## 1. Where things live

- Asset: `S/🗂️catalog/<category-folder>/<asset-id>/🔣️.json` (one file, `$schema` `../../../🧬️schema/🔣️.json#/$defs/AssetDocument`, `version` `semio.staffage/v2`, body under `asset`).
- Category folders (from the manifest): `humans` 👤️humans, `animals` 🐕️animals, `vegetation` 🌳️vegetation, `furniture` 🛋️furniture, `appliances` 🔌️appliances, `objects` 🪑️objects, `vehicles` 🚜️vehicles, `machinery` 🏗️machinery, `components` 🧱️components. A category is a fixed enum of nine ids.
- Renditions (optional): `<asset>/🎭️styles/<style>/🔣️.json`, schema `S/🧬️schema/🎭️style/🔣️.json` (`semio.staffage-style/v1`). Style ids: `realistic` (the asset itself), `goofy`, `aquarell`, `manga`, `futuristic`, `retro`. Registry per style: `S/🗂️catalog/🎭️styles/<style>/🔣️.json`.
- Manifest: `S/🗂️catalog/🔣️.json` (`categories`, `collections`, `entries`). A new asset needs its entry row, and optionally a collection id.
- Schema twin: `S/🧬️schema/🟦️.ts`. Do not touch `AGENTS.md`. Under the volleyball ticket the rule is to edit only your own asset folders plus the manifest row.

## 2. Asset document (AssetDocument.asset)

`additionalProperties: false`. Required keys of `Asset`: `id, category, title, summary, tags, provenance, dimensions, materials, rig, anchors, representations, symbols, poses, clips, thermal, structure, volumes, presentation, exports, completion`.

- `id`: slug (`^[a-z0-9]+(-[a-z0-9]+)*$`, max 64). `category`: one of the nine ids.
- `title`, `summary`: `Text` = `{ "en": "...", "de": "..." }`, both non-empty. There is no default language.
- `tags`: `[{ "id": "slug", "title": {en, de} }]`.
- `provenance`: `{ author, method: "handcrafted", created: "YYYY-MM-DD", references: [{ id, citation, url? }], notes? }`.
- `dimensions`: `{ heightM, widthM, depthM, massKg }`. Must agree with the drawings within max(2 %, 15 mm).
- `materials`: `[{ id, title, emissivity (0,1], source, solarAbsorptivity?, densityKgM3?, conductivityWmK?, specificHeatJKgK?, reference? }]`. `source` enum: `measured | literature | calibrated | authored-estimate | illustrative`.
- `presentation`: `{ defaultPose, defaultClip, defaultScale }`, scale in `50 | 100 | 200 | 500`.
- `exports`: array of the 12 kinds (`svg, pdf, dxf, dwg, png-sequence, mp4, webm, component, glb, fbx, model, model-zip`). The basketball player uses all twelve.
- `completion`: `planned | authored | verified`. The catalog has 375 `authored` and 0 `verified`.

### Rig

`rig`: `{ kind: anatomical|botanical|mechanical|structural, root: slug, bones: [...], radialFolds? }`. Exactly one root (the bone with `parent: null`).

Bone (required `id, parent, title, x, y, angleDeg, lengthM, joint`): `z?`, `mass?` (`{kg, comX, comY, distribution: point|uniform, source, reference?}`), `section?` (`{areaM2, secondMomentM4, extremeFibreM, material, title?}`), `abductionDeg?` (-180..180), `twistDeg?` (-180..180).

Joint: `{ type: fixed|revolute|prismatic, minDeg?, maxDeg?, continuousTwist?, twistMinDeg?, twistMaxDeg?, axisDeg?, minM?, maxM? }`.

Anchor: `{ id, bone, x, y, z?, kind: contact|support|attachment|emitter|load, title, support?, normalDeg?, tiltDeg?, footprintLengthM?, footprintWidthM?, frictionCoefficient? }`.

### Poses

`poses` (minItems 3): `{ id, title, description, bones: { <bone>: BoneOffset }, root?: {x,y,angleDeg}, ground: auto|authored, contacts: [anchor ids], thermal: ThermalBinding, loads: [AppliedLoad], key?: boolean }`. A pose with `key: true` is an in-between key pose and is not offered as a named pose. Every asset needs at least 3 named poses.

BoneOffset: `{ angleDeg?, abductionDeg?, twistDeg?, dx?, dy? }`, in degrees and metres, applied about the bone's own rest axes.

### Clips (minItems 2)

`clips`: `{ id, title, description, durationS (>0, seconds), fps (>0), loop, rootMotion: none|plant, advanceM?, keys: [ClipKey] (minItems 1), contacts: [{anchor, fromS, toS}], phases: [{id, fromS, toS, title, ballistic?}], events: [{t, kind, title, target?}], tracks: [{target, ease, keys: [{t, v}]}] }`.

- Times are seconds (`t`, `fromS`, `toS`). Angles are degrees on bone offsets.
- ClipKey: `{ t (>=0), pose: slug, ease, bones? }`. Ease enum: `linear | smooth | in | out | step`. `smooth` is a C1 Catmull-Rom through the neighbours. Looping clips drop a last key at or beyond the duration.
- Event kinds: `contact-on, contact-off, ignition, shutdown, load-on, load-off, thermal, motion, operating`.
- Track targets: `activityMet`, `externalWorkW`, `breathing`, `emitter:<id>`, `operating:<id>`, `load:<id>`, `region:<id>:(exposedFraction|sunlitFraction|wettedness)`.
- Airborne phases need `ballistic: true`.

### Representations (2D drawings)

`representations` keys exactly `"50","100","200","500"`, each `status` `authored` or `unavailable`. `ScaleBands` (the denominator band of each preset): 50 [20,75], 100 [75,150], 200 [150,350], 500 [350,1000]. The `validRange` of authored reps must tile these bands.

Authored representation (required): `status, denominator, validRange {minDenominator, maxDenominator}, pens {body, detail, texture, glazing, ground} (null = role not drawn), hatches [], geometry {elevation, front, plan} (each minItems 1), decisions`.

`decisions` requires 8 Text fields: `silhouette, retained, merged, omitted, thinElements, hatching, styles, overlays`.

Shape (in `geometry.<view>[]`): `id, bone, role (body|detail|texture|glazing|ground), z, filled, tone, region, material, kind, points, closed, solid`. Shape kinds: `capsule, ellipse, rect, poly, path, member, loft, body`. In the basketball reference the 100 elevation uses `poly` and `loft` only. The `solid` of a shape is `extruded` (z0, z1, sweep) or `revolved` (axisBone, axis, axisX, ...).

Unavailable representation: `{ status: "unavailable", denominator, cause: below-printable-feature|no-physical-depiction, reason, limitingFeature, limitingSizeM, alternatives [] }`.

### 3D volumes

`volumes` keys exactly `"50","100","200","500"`. Each is an `AuthoredVolume` `{ status: "authored", denominator, body: [VolumeSolid] (minItems 1), thermal: [ThermalSolid] (minItems 1), structure: [StructuralSolid] (minItems 1), decisions }` or an `UnavailableVolume` `{status, denominator}`.

VolumeSolid kinds: `box, ellipsoid, capsule, revolve, extrude, loft, polyhedron`. Each is bound to a `bone`, with `material`, `role`, `tone`. Coordinates are metres in the bone rest frame (u along the bone, v normal, w lateral, left is +).

Basketball player at 1:100: 40 body solids (34 `loft`, 3 `capsule`, 3 `ellipsoid`).

### Thermal and structure

- `thermal`: `{ environment (airTempC, meanRadiantTempC, relativeHumidity, windMS, windDirectionDeg, solarWM2, diffuseFraction, pressurePa, plus skyTempC?, groundTempC?), passengers, operating, regions [...], emitters [...], assumptions [Text] }`, with `minimumAirPassageM?`, `referenceEnvironment?`, `baseMet?`, `body?`, `respiration?`.
- ThermalRegion `kind` enum: `skin, clothing, hair, fur, feather, foliage, bark, stem, surface, engine, exhaust, glazing, tyre, wall, heater, lamp, water`. Required: `id, title, kind, model, material, areaM2, characteristicLengthM, geometry, skyViewFactor, layers, heatCapacityJM2K, source`.
- Emitter: `{ id, kind, title, anchor, directionDeg, diameterM, source }` (`kind`: breath, exhaust, vent, flue, fan, transpiration, plume).
- `structure`: `{ gravityMS2, dynamics: quasi-static|inertial, supports: [], assumptions: [Text], clinical: false }`.

### Symbols and the reference assets

`symbols` is an array (may be empty). Basketball has `player-position-mark` (a SymbolRepresentation with `id, title, description, semantics, units, denominators, pens, hatches, geometry, dimensionalNote`).

Concrete references (read with python, not dumped):

- `👤️humans/basketball-player/🔣️.json` (2.08 MB). Rig `anatomical`, root `court`. 33 bones in this order: court, hip-lift, hip-shift, pelvis, torso, chest, neck, head, clavicle-l, upper-arm-l, forearm-l, hand-l, fingers-l, ilium-l, thigh-l, shank-l, foot-l, toe-l, clavicle-r, upper-arm-r, forearm-r, hand-r, fingers-r, ilium-r, thigh-r, shank-r, foot-r, toe-r, ball-lift, ball-shift, ball-turn, ball-side, ball. Joint types used: fixed (court, ball-turn, ball), prismatic (hip-lift, hip-shift, ball-lift, ball-shift, ball-side) and revolute (the rest). Anchors: contact-l, contact-r, heel-l, heel-r, mouth, grip-l, grip-r, lumbar, nostrils, crown.
- Poses (5): `dribbling`, `dribble-bounce` (key), `jump-shot-set`, `jump-shot-release` (no contacts, airborne), `standing-with-ball`. `presentation`: defaultPose `dribbling`, defaultClip `dribble`, defaultScale 100.
- Clips (2): `dribble` (durationS 0.5, fps 30, loop true, rootMotion none; keys `dribbling@0 ease in`, `dribble-bounce@0.2 ease out`; phases `push` 0–0.2 and `rebound` 0.2–0.5; 2 motion events; tracks activityMet 6.5, breathing 1, emitter:plume 1). `idle-breathing` (durationS 4, fps 30, loop true; keys `standing-with-ball@0` and `@2`, both `smooth`; tracks activityMet and breathing). There is no jump-shot clip, only the two poses.
- `🪑️objects/used-basketball-hoop/🔣️.json` (460 KB). Category objects, rig `mechanical` (root `footing`, 7 bones), poses `in-service, maintenance, in-use, storm`, clips `lowering` (16 s, no loop) and `dunk` (2.4 s), dims 3.8 × 2.076 × 1.2 m, 134.8 kg, styles realistic only.
- `🪑️objects/used-football-goal/🔣️.json` (310 KB). Rig `structural` (root `ground`, 14 bones), poses `in-service, maintenance, in-use, tipping-check, crossbar-hang, lifted`, clips `lift-out` (40 s), `shot-on-crossbar` (1.6 s), `tipping-check` (12 s), dims 2.68 × 2.9 × 5.48 m, 235.1 kg.

## 3. Styles: required or optional?

Optional. The schema does not require any rendition. `realistic` is always present (the asset itself). Other styles are added only as rendition files.

- Asset folders: realistic only for 338 of 375 entries. 18 have all six styles.
- Rendition file: `<asset>/🎭️styles/<style>/🔣️.json` with `{ "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": { asset, style, provenance, representations: {"50".."500": {status, denominator, validRange, geometry, decisions}}, volumes: {"50".."500": ...} } }`.
- Shapes in a rendition carry a required `swatch` (palette entry of the style). Asset representations forbid `swatch`.
- The manifest row's `styles` must equal `realistic` plus every style whose rendition file exists (validator `manifest-styles-mismatch`).
- Pens for renditions are in the style registry, not in the rendition.

## 4. Manifest row

`🗂️catalog/🔣️.json` `entries[]` (ManifestEntry, all required): `id, category, styles, title, heightM, widthM, powerW, poses, clips, representations, symbols, analytics, exports, distinction, completion`.

Basketball row (abridged, actual values):

```json
{"id":"basketball-player","category":"humans","styles":["realistic","goofy","aquarell","manga","futuristic","retro"],
 "title":{"en":"Basketball Player","de":"Basketballspielende Person"},"heightM":1.851,"widthM":0.67,"powerW":869.7,
 "poses":["dribbling","jump-shot-set","jump-shot-release","standing-with-ball"],"clips":["dribble","idle-breathing"],
 "representations":{"50":"authored","100":"authored","200":"authored","500":"authored"},"symbols":["player-position-mark"],
 "analytics":["thermal","transport","structural"],"exports":["svg","pdf",...],
 "distinction":{"en":"...","de":"..."},"completion":"authored"}
```

- `poses` lists only non-key poses; `clips` all clips; `heightM`/`widthM` mirror `dimensions`.
- `powerW` is derived from the asset (`totalPowerW`, rounded to 0.1 W); the generator `writeManifestRow` in the HW-07 scripts does exactly this. Check: `⚡️asset-power` test.
- `representations` values: `authored | unavailable` per scale. `analytics`: subset of thermal, transport, structural.
- `collections[]`: `{id, title, description, assets: [slugs]}`. `sports-and-leisure` lists basketball-player, tennis-player, and others. 274 of 375 entries are in some collection, 116 are in none, so a collection is optional but must reference existing ids.

## 5. Validation, tests and targets

Run everything through the `repo` binary (`/Users/ueli/.local/bin/repo`). Commands are verified from the source files.

Catalog check (validation, evaluation at every pose, 9 instants per clip, thermal, structure, 7 modes, 3 views, print suitability at every authored scale):

```
repo tools exec bun -- 🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --asset <asset-id>
```

Options: `--category <id>`, `--file <asset json>`, `--catalog <root>`, `--samples 9`, `--profile office-laser` (default), `--no-physics`. Exit code 1 on any failing asset. Without `--asset`/`--category` it validates the whole manifest and loads all 375 assets (about 2.1 GB).

Preview (visual check, PNG per view):

```
repo tools exec bun -- 🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🖨️preview/🟦️.ts --asset <id> --scale 500|200|100|50 [--sheet] [--print-size] --out <dir>
```

Package targets (`📦️packages/🟦️typescript/📋️project.json`, package `@teaching/staffage`):

- `repo run @teaching/staffage:test` (vitest over every `🧪️tests/<case>/🟦️.ts`, `repo ./📜️script.ts test [exhaustive]`)
- `repo run @teaching/staffage:typecheck`
- `repo run @teaching/staffage:export-models` (writes GLB, FBX, model JSON, ZIP into `📤️dist/🧊️models`; `--asset a,b`, `--scale`, `--style`)

Direct vitest with a filter (from the repo root, per the README):

```
repo exec -- bun node_modules/vitest/vitest.mjs run --configLoader native --config 🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎚️config/🟦️.ts <filter>
```

Other targets: `repo run @teaching/staffage-site:dev|build`, `@teaching/staffage-react`.

Tests that iterate all catalog assets (loaded via `loadCatalogFromFiles`, `streamAssetsFromFiles` or `assetPathsFromFiles` in `🔨️modules/🗂️catalog/📥️files/🟦️.ts`), with their `🧪️tests/` folder:

- `🧊️catalog-silhouette`: silhouette guard for every asset at every authored scale (bounding box within one feature, Hausdorff, IoU >= 0.92). Its doc comment still says 152 assets; the catalog has 375.
- `🔭️multiview-coverage`: asset x scale x viewpoint x mode x pose matrix, top/front/side coverage.
- `🕳️valid-range-coverage`: `valid-range-gap`.
- `🎭️style-scales`, `🎭️style-schema`, `🎭️style-paint`, `🎭️style-volumes`.
- `🧬️schema-conformance`, `🏷️tag-titles`, `⚡️asset-power`, `✅️asset-validation` (semantic rules: unique ids, single-root rig, every reference resolves, >=3 poses, >=2 clips, ascending key times, joint limits, English and German texts).
- `🌡️catalog-physics`, `🏗️structure-oracle`, `🧊️model-catalog` (exports and checks every asset; about 8 minutes, 2.6 GB).
- Also: `🏷️cast-provenance`, `🧊️cast-lod`, `🧊️model-roundness`, `🧊️model-silhouette`, `🧊️thermal-scenarios`, `🫗️bounded-model-export`, `🌤️reference-environment`, `🚀️export-performance`, `🎯️bounded-catalog-load`, `📐️plan-dimension`, `💨️transport-field`.

Tests and oracles are Vitest plus Gherkin `🥒️.feature` plus Python oracles (`🐍️.py`, run through pinned `uv`). Each test folder pairs `🟦️.ts`, `🥒️.feature` and `🐍️.py`.

## 6. Hand-authored or generated?

The catalog JSON is hand-designed, but large files are written by scripts kept in ticket folders.

- Human wave (ticket `☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE`): workers HW-01..HW-18, each with generators in `🧰️scripts/HW-<nn>/`. Example: `🧰️scripts/HW-07/basketball-player.ts` (`bun basketball-player.ts [--no-save]`). It derives the rig and shapes from a catalog source asset (the jogger), with design constants in the file. `saveHuman` writes `👤️humans/<id>/🔣️.json` with `JSON.stringify(doc, null, 1)`. `writeManifestRow` writes the manifest row to `📥️manifest-rows/<id>.json`, and the coordinator syncs the manifest. Note that the HW-07 report says the worker was cut off before writing its report, so a finisher wrote it.
- Brief rules (`☀️22/.../📋️brief.md` and `authoring-v2.md` in `🌙️10/☀️29/ARCHITECTURAL-STAFFAGE-ARCHIVE`): "Everything is handcrafted". Scripts may compute coordinates, mirror, convert units or write JSON. The author designs and reviews every shape and number. No generic simplification may produce a representation. Only assigned asset folders may be edited, and the manifest is never edited by workers.
- Volume authoring: `☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE` (not under 🌙️11 directly, it is under `🌙️11/☀️10`). Python and TS authoring scripts such as `sample-volume-author.py`, `authoring-components.md`, `volume-agreement.md`.
- Styles: `☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO` (scripts `retro-author.py`, `goofy-author.py`, `manga-volumes-author.py`, `*-validate.ts`), and `☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES` (`rollout-status.py`, `check-styles-all.ts`, `check-volumes.ts`, `queue.py`).

Workflow to copy (from the human wave brief and authoring-v2): put scratch scripts in `<ticket>/🧰️scripts/<worker>/`, generated previews and tool output in `<ticket>/🗑️generated/<worker>/`, and delete the generated folder when done. Never edit `🗂️catalog/🔣️.json` from an asset worker: add the row through the coordinator or in the same change, then run `🩺️check`.

## 7. Checklist for each volleyball asset

1. Choose `category` (humans for players; objects or components for ball, net, court; check which fits the rule that a category is one of nine).
2. Write `🗂️catalog/<folder>/<slug>/🔣️.json`: at least 3 named poses, 2 clips, all four `representations` and `volumes` keys, rig with one root, anchors for every contact, decisions in both languages.
3. Add a manifest row to `entries` (fields above), and optionally a collection entry (`sports-and-leisure` fits the players and ball).
4. Run `repo tools exec bun -- …/🩺️check/🟦️.ts --asset <id>` until it prints the check mark, then the preview at each scale.
5. Run `repo exec -- bun node_modules/vitest/vitest.mjs run … <filter>` for `✅️asset-validation`, `🧊️catalog-silhouette`, `🔭️multiview-coverage`, `🕳️valid-range-coverage`, `⚡️asset-power`, `🧬️schema-conformance` and `🏷️tag-titles`.
6. Set `completion` to `authored`. `verified` is not used anywhere yet.
