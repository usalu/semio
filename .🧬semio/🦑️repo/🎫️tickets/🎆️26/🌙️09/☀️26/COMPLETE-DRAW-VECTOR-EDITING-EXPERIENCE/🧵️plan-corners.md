# 🧵️ Plan: persisted `DrawingPathBody.corners` (schema, batch 5)

> **Read the anchors again before applying.** Layers move to shared pages (`🏔️large-drawings.md`, "Document copies") after the features are mounted and before the first schema batch. That work touches scene preparation, `region-job`, the clipboard and the SQLite, SVG and PDF paths.

`D`, `S` as in the brief, `TR` = `D/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧬️schema/🧬️mutations`, `H` = `D/🔨️modules/🏠️host/🧰️owned`. Nothing applied, compiled or run. Follow `🧬️schema-field-checklist-dec22.md`; behaviour is section 3 of `🧵️plan-outlines.md`.

## Type and rules
`DrawingCorner { index: usize, radius: f64 }`; `corners?: DrawingCorner[]` on the path body and on `update-path-geometry`, beside `segments`. Ordinals strictly ascending and in range of the segments **in the same event**; radii finite and not negative; absent means none; an empty list is refused so that there is one canonical form. Shared rows: `G/🔘️corner-rounding/🧪️tests/🧫️fixtures/🔣️.json` `validation`.
The list is declared **after** `segments` everywhere (DSL field ids are declaration indices).
An absent list on `update-path-geometry` means the path has no corners afterwards (it replaces the geometry), so every writer below must pass the list it wants to keep.



## 1. Model

`S/🧬️schema/🦀️.rs` — `DrawingPathBody`

Find:
````
    #[dsl(statements, block)]
    pub segments: semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>,
}
````
Replace with:
````
    #[dsl(statements, block)]
    pub segments: semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub corners: Option<semio_framework_value_persistent::list::PagedList<DrawingCorner, {usize::MAX}>>,
}
````

`S/🧬️schema/🦀️.rs` — batch 4 adds `WidthStop` at the same place

Find:
````
pub struct GradientStop {
    pub offset: f64,
    pub color: [f64; 4],
}

````
Replace with:
````
pub struct GradientStop {
    pub offset: f64,
    pub color: [f64; 4],
}

/// 🔘️ The corner radius at the anchor ending segment `index`.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingCorner {
    pub index: usize,
    pub radius: f64,
}

````

`S/🧬️schema/🦀️.rs`

Find:
````
flattened_layer_body_tree!(DrawingPathBody { segments: "segments" });
````
Replace with:
````
flattened_layer_body_tree!(DrawingPathBody { segments: "segments", corners: "corners" if |body: &DrawingPathBody| body.corners.is_some() });
````

`create_drawing_path_layer` and every `DrawingPathBody {` literal get `corners: None`. `G/🔘️corner-rounding`: replace its `Corner` struct with `pub use semio_s_artifact_draw_drawing_model::DrawingCorner as Corner;`.


## 2. Validation, fault notices, schemas

- Rust `✅️validation/🦀️.rs` (path arm) and TS `✅️validation/🟦️.ts`: the three rules; `🔮️oracle.mjs` and `🧪️.json` cases (ascending valid; empty, repeated, descending, out of range, negative invalid).
- `📢️fault-notices/🦀️.rs`: `drawing.document.path-corners-must-ascend-within-the-segments` (also for an empty list), `…path-corner-radii-must-be-finite-and-non-negative`, the same codes the modules answer — EN "These corner radii are not allowed. Round existing corners with a radius of zero or more.", DE "Diese Eckenradien sind nicht zulässig. Runde vorhandene Ecken mit einem Radius ab null."
- `S/🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}` (type, owned guard) and the mirrors in `🧬️mutations/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}`; `TR/✏️update-path-geometry/{🔣️.json,🧬️schema/🔣️.json,🦠️mutation/🟦️.ts}`; `TR/../🔮️oracles/🔣️.json`.


## 3. Event, delta, inverses

`TR/✏️update-path-geometry/🦠️mutation/🦀️.rs`

Find:
````
    pub segments: semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>,
}
````
Replace with:
````
    pub segments: semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub corners: Option<semio_framework_value_persistent::list::PagedList<semio_s_artifact_draw_drawing_model::DrawingCorner, {usize::MAX}>>,
}
````

- `update_path_geometry(layer_id, segments)` gets a third argument `corners`; the compiler then lists every writer (section 4).
- `🔺️diff`: validate the list against `payload.segments` (fatal `mutation.invariant`); the no-op test becomes `path.segments == payload.segments && path.corners == payload.corners`.
- `↩️inverse`: `update_path_geometry(id, path.segments.clone(), path.corners.clone())`.
- `TR/📍️drag-path-points`: forward diff keeps the path's corners (anchors keep their ordinals); its `↩️inverse` passes `path.corners.clone()`.
- `S/🧬️schema/🔺️diff/🦀️.rs`: `DrawingLayerPatch.path_corners: Option<DrawingCornersPatch { value: Option<list> }>` beside `path_segments` (clearing must be expressible), its schema, GraphQL and proto; `diff_set_path_geometry` sets both, `diff_set_path_geometries` (drag) sets segments only.
- `🔺️diff/🩹️apply-delta/🦀️.rs`: at `path.segments = segments.clone();`, at the inverse arm `DrawingLayerNode::Path(path) if self.path_segments.is_some()` and at `take!(path_segments);` handle `path_corners` the same way. `🔺️diff/🧳️retained` likewise.
- `🧬️mutations/🧳️retained/{↩️inverse,🔺️decision}/🦀️.rs` and `🦀️.rs`: the `UpdatePathGeometry` arms clone, compare and retire `corners` after `segments`.
- `H`: `🪜️candidate-step` (both `UpdatePathGeometry` arms), `🧩️mutation-candidate` (`patch.path_segments`), `🔏️digest/🧾️mutation-digest` (`DrawingMutation::UpdatePathGeometry(value) => match self.phase`) and the layer semantic digest: emit nothing when absent. `🏟️arena` clone totals: add the vector.


## 4. Every place that writes path geometry

| Writer | Passes |
|---|---|
| `E/🎮️commands/✏️edit-path` (both `update_path_geometry(` calls) | `remap(&path.segments, corners, &edit)`; for `Nodes` the same edit value; empty → `None` |
| `E/🎮️commands/✂️delete-selection` (point deletion) | `remap(…, PathEdit::DeletePoints)` |
| `E/…/🎛️edit-selection/🪡️paths` (cut, join, combine, release) | `adopt_corners` over the raw segments (cut, join, combine, release, simplify); the code is in `🧵️plan-outlines.md` §3. New path layers are built by `path_layer_with` |
| `CP/🖊️pen-draft` (`pen_path_edit`, `continue_path`) | appending keeps the list; continuing from the start reverses (remap `Reverse`) then appends; converting a point uses remap of that edit |
| `E/…/🧵️region-job` outline, offset, flatten; eraser; boolean | baked outline in, `None` out |
| `…/📉️simplify` | keep corners of untouched runs by shifted ordinal, drop the rest |
| `📍️drag-path-points`, canvas node drag | unchanged list |
| SVG/PDF import, factories, generators, brush, pencil, shapes to path | `None` |
| `E/🎮️commands/🎛️edit-selection/🦀️.rs:80` (`toPath` builds a `DrawingPathBody` literal) | `corners: None` |
| `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs` (writes no event, but its point-drag preview and node handles write path geometry into the scene) | raw segments, then rounded; code in `🧵️plan-outlines.md` §7 |
| `TR/✏️update-path-geometry/↩️inverse`, `TR/📍️drag-path-points/↩️inverse` | the body's own list |
| `E/🎮️commands/🔘️set-path-corners` | the planned list |
| Tests calling `update_path_geometry`: `H/🧪️tests/🔬️retained-mutation-authority/✏️edit-laws` (4), `G/✏️editing/🧪️tests`, `TR/✏️update-path-geometry/🧪️tests` | `None` |
| Transform bake into segments | radius times `sqrt(\|det\|)` |
| Style transfer | does not touch geometry |


## 5. Codecs

- Text and binary come from the derives; update `🚪️io/📝️text/{📸️snapshot,🧬️mutations}/{📖️.grammar.semio,🔤️.ebnf,🅰️.g4}` from a printed round trip (`Option<list of records>` after a statements block is unverified).
- SQLite (`📸️snapshot/{🗄️.sql,🦀️.rs,🟦️.ts}`): table `draw_path_corner(id INTEGER PRIMARY KEY, path INTEGER NOT NULL REFERENCES draw_path(id), ordinal INTEGER NOT NULL, segment INTEGER NOT NULL, radius INTEGER NOT NULL REFERENCES draw_scalar(id))`; `TABLES` entry `("draw_path_corner",5)` and its length plus one; add to the TS `names` list. Absent list, no rows.
- Clipboard: `🛫️encode` gets a `Corners` view beside `Segments`; `🛬️decode` strips `corners` like `segments` (add to the allowed `"path"` keys, a `Kind::Corners`, and the append arm), since a long list exceeds the 128-value bound.
- SVG export writes the rounded outline and import reads plain segments; PDF paints the outline.
- All-fields fixture: a path with two corners.


## 6. Tests

Capture today's bytes and digests **before** editing and keep them as literals.
- `an_absent_corner_list_keeps_canonical_bytes` (`🚪️io/💾️binary/📸️snapshot/🧪️tests` and `📝️text`): a path layer and an `update-path-geometry` without corners.
- `an_absent_corner_list_keeps_the_mutation_digest` (`H/🧪️tests/…/🔏️digest-laws`).
- `undo_restores_corners` (`TR/✏️update-path-geometry/🧪️tests`): split, then inverse, gives the old segments and radii.
