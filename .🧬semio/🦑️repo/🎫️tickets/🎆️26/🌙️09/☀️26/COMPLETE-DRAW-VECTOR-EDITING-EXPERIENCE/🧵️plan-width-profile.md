# 🧵️ Plan: persisted `StrokeStyle.widthProfile` (schema only)

> **Read the anchors again before applying.** Layers move to shared pages (`🏔️large-drawings.md`, "Document copies") after the features are mounted and before the first schema batch. That work touches scene preparation, `region-job`, the clipboard and the SQLite, SVG and PDF paths.

## Added after the audit of 23 December
1. §5: one construction site was missing, the PDF import literal `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🦀️.rs:421`. **The colour session adds `width_profile: None` there itself.**
2. New §11: every other place that handles `dashOffset`, with why none needs an edit.
Nothing else changed: model, codes, notices, schemas, codecs and SQLite are as before.

`D`, `S` as in `🧭️feature-brief-dec22.md`, `H` = `D/🔨️modules/🏠️host/🧰️owned`. Nothing here was applied, compiled or run. Anchors were counted once in the tree of 2026-12-22; re-read before each edit.
Batch 4 of `🧭️schema-order-dec22.md`, together with `swatch?`. Behaviour (rendering, tool, inspector) is in `🧵️plan-outlines.md`.

## Rules
- Type `WidthStop { at, left, right }`; field `widthProfile?: WidthStop[]` on a stroke. `at` strictly ascending within 0..1, `left`/`right` finite and not negative (factors of half the stroke width), 1 to 64 stops. Absent means a plain stroke; an empty list is invalid.
- **The new field is declared last in `StrokeStyle`.** DSL field ids are declaration indices (`✨️derive/🏗️record-field-codegen`, `id: index as u16`), so a field inserted before `paint` renumbers `paint` and changes the bytes of every gradient stroke. `swatch?` must be appended too (either order between the two, both after `paint`).
- Shared rows: `S/🧬️schema/🧮️geometry/🪄️width-profile/🧪️tests/🧫️fixtures/🔣️.json` (`validation`).

## Agreed with the colour session

- Field order: existing fields, `paint?`, `swatch?`, `widthProfile?`. Proto numbers follow it: `swatch` 12, `width_profile` 13.
- `StrokeStyle::decorated()` in `S/🧬️schema/🦀️.rs` gains `|| self.width_profile.is_some()` in this batch: find `self.align.is_some() || self.start_arrow.is_some() || self.end_arrow.is_some()`. `🎀️decoration` itself is changed later by the paths session.
- Semantic digest tags 256 to 259 belong to the width profile; `swatch` needs its own tag outside them.
- All construction sites, tests included, are edited by the colour session.

## Before editing: capture today's values
Encode the stroke fixtures named under "Tests" with the unchanged tree and paste the results into those tests as literals. A literal taken after the change proves nothing.



## 1. Model

`S/🧬️schema/🦀️.rs`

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

/// 🎚️ The width of a stroke at the arc-length fraction `at`: `left` and `right` of travel as factors of half the stroke width.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct WidthStop {
    pub at: f64,
    pub left: f64,
    pub right: f64,
}

````

`S/🧬️schema/🦀️.rs`

Find:
````
    #[dsl(statements)]
    pub paint: Option<FillStyle>,
}
````
Replace with:
````
    #[dsl(statements)]
    pub paint: Option<FillStyle>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub width_profile: Option<semio_framework_value_persistent::list::PagedList<WidthStop, {usize::MAX}>>,
}
````

`S/🧬️schema/🦀️.rs` — `StrokeStyle::solid`

Find:
````
start_arrow: None, end_arrow: None, paint: None }
````
Replace with:
````
start_arrow: None, end_arrow: None, paint: None, width_profile: None }
````

`S/🧬️schema/🖊️stroke/🦀️.rs`

Find:
````
pub const MAX_MITER_LIMIT: f64 = 1000.0;

````
Replace with:
````
pub const MAX_MITER_LIMIT: f64 = 1000.0;
/// 🧱️ The most stops one width profile holds.
pub const MAXIMUM_WIDTH_STOPS: usize = 64;

````

`S/🧬️schema/🧮️geometry/🪄️width-profile/🦀️.rs` (once mounted): delete its `MAXIMUM_WIDTH_STOPS` const and `WidthStop` struct and write `pub use semio_s_artifact_draw_drawing_model::{WidthStop, stroke::MAXIMUM_WIDTH_STOPS};`. Its `validate_width_stops` stays; the document validator below states the same three rules.


## 2. Validation and fault notices

`S/🧬️schema/✅️validation/🦀️.rs`

Find:
````
require(stroke.dash_offset.is_none_or(f64::is_finite),"drawing.document.dash-offsets-must-be-finite")?;
````
Replace with:
````
require(stroke.dash_offset.is_none_or(f64::is_finite),"drawing.document.dash-offsets-must-be-finite")?;if let Some(stops)=&stroke.width_profile{require(!stops.is_empty()&&stops.len()<=crate::stroke::MAXIMUM_WIDTH_STOPS,"drawing.document.width-profiles-hold-1-to-64-stops")?;let mut last=None;for stop in stops.iter(){tick().await;require(unit(stop.at)&&last.is_none_or(|at|at<stop.at),"drawing.document.width-stops-ascend-within-0-and-1")?;require(nonnegative(stop.left)&&nonnegative(stop.right),"drawing.document.width-factors-must-be-finite-and-non-negative")?;last=Some(stop.at);}}
````

`S/🧬️schema/✅️validation/🟦️.ts`

Find:
````
if(a.stroke.dashOffset!==undefined)check(finite(a.stroke.dashOffset),'Drawing dash offsets must be finite.');
````
Replace with:
````
if(a.stroke.dashOffset!==undefined)check(finite(a.stroke.dashOffset),'Drawing dash offsets must be finite.');if(a.stroke.widthProfile!==undefined){const stops=a.stroke.widthProfile;check(stops.length>=1&&stops.length<=64,'Drawing width profiles hold 1 to 64 stops.');let last=-1;for(const stop of stops){yield;check(unit(stop.at)&&value(stop.at)>last,'Drawing width stops ascend within 0 and 1.');check(nonnegative(stop.left)&&nonnegative(stop.right),'Drawing width factors must be finite and non-negative.');last=value(stop.at)}}
````

`S/🧬️schema/📢️fault-notices/🦀️.rs` — the list looks sorted; move the rows if a test demands order

Find:
````
            ("drawing.document.text-can-only-follow-a-path-or-shape-layer"
````
Replace with:
````
            ("drawing.document.width-factors-must-be-finite-and-non-negative", LocalizedLabel::native("This width profile is not allowed. Use 1 to 64 stops at rising positions from 0 to 1 with widths of zero or more.", "Dieses Breitenprofil ist nicht zulässig. Verwende 1 bis 64 Stopps an aufsteigenden Positionen von 0 bis 1 mit Breiten ab null.")),
            ("drawing.document.width-profiles-hold-1-to-64-stops", LocalizedLabel::native("This width profile is not allowed. Use 1 to 64 stops at rising positions from 0 to 1 with widths of zero or more.", "Dieses Breitenprofil ist nicht zulässig. Verwende 1 bis 64 Stopps an aufsteigenden Positionen von 0 bis 1 mit Breiten ab null.")),
            ("drawing.document.width-stops-ascend-within-0-and-1", LocalizedLabel::native("This width profile is not allowed. Use 1 to 64 stops at rising positions from 0 to 1 with widths of zero or more.", "Dieses Breitenprofil ist nicht zulässig. Verwende 1 bis 64 Stopps an aufsteigenden Positionen von 0 bis 1 mit Breiten ab null.")),
            ("drawing.document.text-can-only-follow-a-path-or-shape-layer"
````

`S/🧬️schema/✅️validation/🔮️oracle.mjs`: after `if(a.stroke.dash)check(a.stroke.dash,{type:'array',items:nonnegative});` add
`if(a.stroke.widthProfile){check(a.stroke.widthProfile,{type:'array',minItems:1,maxItems:64,items:{type:'object',required:['at','left','right'],properties:{at:unit,left:nonnegative,right:nonnegative}}});check(a.stroke.widthProfile.every((s,i,l)=>i===0||l[i-1].at<s.at),{const:true})}`.
`✅️validation/🧪️.json` `cases`, next to "Negative Dash Length": `{"name":"Width Profile","patch":[{"op":"add","path":"/layers/0/children/0/attributes/stroke/widthProfile","value":[{"at":0,"left":1,"right":1},{"at":1,"left":0,"right":0}]}],"valid":true}`, plus invalid rows with values `[]`, two stops at `0.5`, `at` 1.5 and `left` -1. Check the case count asserted by the harness.


## 3. Schemas and TypeScript

`S/🧬️schema/🔣️.json`: in `$defs` add
```json
"WidthStop": { "type": "object", "additionalProperties": false, "required": ["at", "left", "right"], "properties": { "at": { "type": "number", "minimum": 0, "maximum": 1 }, "left": { "type": "number", "minimum": 0 }, "right": { "type": "number", "minimum": 0 } } }
```
and in `StrokeStyle.properties`, beside `miterLimit`:
```json
"widthProfile": { "type": "array", "minItems": 1, "maxItems": 64, "items": { "$ref": "#/$defs/WidthStop" }, "x-semio-ui": { "role": "value", "label": { "en": "Width profile", "de": "Breitenprofil" }, "description": { "en": "Widths along the path as factors of the stroke width.", "de": "Breiten entlang des Pfads als Faktoren der Konturstärke." }, "group": "style", "order": 100 } }
```
Copy the `x-semio-ui` shape the neighbours of `WidthStop`-like `$defs` use if the schema laws require UI text per property.
Same two additions (without `x-semio-ui`) in `S/🧬️schema/🖊️stroke/🧬️schema/🔣️.json` (local `$defs/WidthStop`, `"widthProfile"` beside `"dashOffset"`) and in `D/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧬️schema/🧬️mutations/🖊️replace-layer-stroke/🧬️schema/🔣️.json` (inline items beside its `miterLimit`). `🔺️diff/🔣️.json` uses `$ref` and needs nothing.

`S/🧬️schema/🔗️.graphql`

Find:
````
  paint: FillStyle
}
````
Replace with:
````
  paint: FillStyle
  widthProfile: [WidthStop!]
}
type WidthStop { at: Float! left: Float! right: Float! }
````

`S/🧬️schema/🧬️mutations/🔗️.graphql`

Find:
````
  paint: FillStyle
}
````
Replace with:
````
  paint: FillStyle
  widthProfile: [WidthStop!]
}
type WidthStop { at: Float! left: Float! right: Float! }
````

`S/🧬️schema/🛰️.proto` — take the next free number if `swatch` got 12

Find:
````
  optional FillStyle paint = 11;
}
````
Replace with:
````
  optional FillStyle paint = 11;
  repeated WidthStop width_profile = 12;
}
message WidthStop { double at = 1; double left = 2; double right = 3; }
````

`S/🧬️schema/🟦️.ts`

Find:
````
export interface DrawingStroke {
````
Replace with:
````
export interface DrawingWidthStop {at:Binary64;left:Binary64;right:Binary64}
export interface DrawingStroke {
````

`S/🧬️schema/🟦️.ts`

Find:
````
endArrow?:"arrow"|"triangle"|"circle"|"square"|"bar";paint?:DrawingFill}
````
Replace with:
````
endArrow?:"arrow"|"triangle"|"circle"|"square"|"bar";paint?:DrawingFill;widthProfile?:DrawingWidthStop[]}
````

`S/🧬️schema/🟦️.ts`

Find:
````
if(p.paint!==undefined)out.stroke.paint=ownedPaint(p.paint,at+'.stroke.paint');
````
Replace with:
````
if(p.paint!==undefined)out.stroke.paint=ownedPaint(p.paint,at+'.stroke.paint');if(p.widthProfile!==undefined)out.stroke.widthProfile=ownedArray(p.widthProfile,at+'.stroke.widthProfile').map((v,i)=>{const s=ownedRecord(v,at+'.stroke.widthProfile['+i+']');return{at:ownedWord(s.at,at+'.stroke.widthProfile.at'),left:ownedWord(s.left,at+'.stroke.widthProfile.left'),right:ownedWord(s.right,at+'.stroke.widthProfile.right')}});
````

`S/🧬️schema/🧬️mutations/🟦️.ts`

Find:
````
  paint?: import("../🟦️.ts").DrawingFill;
}

/** ♻️ Mirrors Rust `ReplaceLayerStroke`
````
Replace with:
````
  paint?: import("../🟦️.ts").DrawingFill;
  widthProfile?: { at: number; left: number; right: number }[];
}

/** ♻️ Mirrors Rust `ReplaceLayerStroke`
````


## 4. Text codecs and grammars

The derive prints fields in declaration order, so the profile follows the paint block inside `stroke { }` as `width-profile=…`. A keyed field after a `#[dsl(statements)]` block is **unverified**: round-trip a gradient stroke with a profile first, then copy the printed form into the grammars. `Option<PagedList<record>>` is classified `OptionScalar` (`#[dsl(table)]` is ignored there), so expect a list of records, not a table.
- `S/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio` and `…/🧬️mutations/📖️.grammar.semio`: in `opt-stroke` / `stroke-block` replace `fill? "}"` with `fill? opt-width-profile "}"` and add `opt-width-profile = (SP "width-profile=" …)?`.
- `…/📸️snapshot/🔤️.ebnf`, `…/🧬️mutations/🔤️.ebnf`: after `[ fill ]` in the stroke rule add `opt width profile`.
- `…/📸️snapshot/🅰️.g4`, `…/🧬️mutations/🅰️.g4`: after `fill?` in `optStroke` / `strokeBlock` add `optWidthProfile`.
Binary snapshot, mutation and diff codecs come from the derives; their `.ksy/.abnf/.spicy` files list no stroke field.


## 5. Construction sites (`width_profile: None`)

Every full literal below gets `, width_profile: None` before its closing brace (they list `paint` explicitly, no `..`):

- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs`: `Ok(StrokeStyle {color,` (line 177). Line 684 uses `..` and needs nothing.
- `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`: `Some(StrokeStyle{miter_limit,` — see 7, it passes `width_profile`.
- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🦀️.rs`: `StrokeStyle {color,width,cap:line.cap,` (line 421), **added by the colour session**. Its TypeScript twin needs nothing (the field is optional).
- `S/🧬️schema/🎬️scene/📋️prepare/🦀️.rs`: `end_arrow:s.end_arrow,paint:None}` (rendering copies it in the behaviour plan).
- Tests: `H/🧪️tests/🔬️retained-mutation-authority/{🔏️digest-laws (5),🧬️snapshot-laws,🧩️candidate-laws,🧰️kit}/🦀️.rs`; `S/🚪️io/{🧪️tests,📝️text/📸️snapshot/🧪️tests,💾️binary/📸️snapshot/🧪️tests}/🔬️unit/🦀️.rs`; `S/🧬️schema/🎬️scene/📷️raster/🧪️tests/🔬️unit/🦀️.rs` (2); `S/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` (2).
`S/🧬️schema/🧮️geometry/⚖️appearance-scale` needs nothing (factors are relative; it clones the stroke). `🧬️mutations/🦀️.rs` field patches clone the stroke and keep the profile.


## 6. Host: digest and clone work

`D/🔨️modules/🏠️host/🧰️owned/🔏️digest/🧮️semantic-digest/🦀️.rs`

Find:
````
    pub index: usize,
    pub terminal: bool,
}

impl DrawingStrokeDigestAuthority {
````
Replace with:
````
    pub index: usize,
    pub profile: bool,
    pub terminal: bool,
}

impl DrawingStrokeDigestAuthority {
````

`D/🔨️modules/🏠️host/🧰️owned/🔏️digest/🧮️semantic-digest/🦀️.rs`

Find:
````
Self { paint: None, painted: false, phase: 0, index: 0, terminal: false }
````
Replace with:
````
Self { paint: None, painted: false, phase: 0, index: 0, profile: false, terminal: false }
````

`D/🔨️modules/🏠️host/🧰️owned/🔏️digest/🧮️semantic-digest/🦀️.rs` — the anchor closes the `if !self.painted` block of the stroke authority; check it is that one

Find:
````
                self.painted = true;
            }
            return Ok(false);
        }

````
Replace with:
````
                self.painted = true;
            }
            return Ok(false);
        }
        if self.profile {
            let stops = value.width_profile.as_ref().ok_or("drawing-store.digest-width-profile-missing")?;
            if self.index == 0 {
                credit.source_vec(stops)?;
                credit.derived_vec(stops)?;
                credit.scalar_usize(digest, 256, stops.len(), cx)?;
            } else {
                let at = self.index - 1;
                let stop = *stops.get(at / 3).ok_or("drawing-store.digest-width-profile-index")?;
                credit.scalar_f64(digest, 257 + (at % 3) as u16, [stop.at, stop.left, stop.right][at % 3], cx)?;
            }
            self.index += 1;
            self.terminal = self.index == 1 + 3 * stops.len();
            return Ok(self.terminal);
        }

````

`D/🔨️modules/🏠️host/🧰️owned/🔏️digest/🧮️semantic-digest/🦀️.rs` — an absent profile emits nothing, so today's digests stay

Find:
````
                phase => phase + 1,
            };
        }
        Ok(self.terminal)
    }
}

pub(super) struct DrawingPathSegmentDigestAuthority {
````
Replace with:
````
                phase => phase + 1,
            };
        }
        if self.terminal && value.width_profile.is_some() {
            self.terminal = false;
            self.profile = true;
            self.index = 0;
        }
        Ok(self.terminal)
    }
}

pub(super) struct DrawingPathSegmentDigestAuthority {
````

`D/🔨️modules/🏠️host/🧰️owned/🏟️arena/🧬️snapshot-clone/🦀️.rs`

Find:
````
    if let Some(paint) = value.paint.as_ref() {
        let paint = drawing_fill_clone_work_totals(paint)?;

````
Replace with:
````
    if let Some(stops) = value.width_profile.as_ref() {
        let (stop_items, stop_bytes) = DrawingLayerCloneWorkAuthority::vector(stops)?;
        items = items.checked_add(stop_items).ok_or("drawing-store.mutation-clone-item-overflow")?;
        bytes = bytes.checked_add(stop_bytes).ok_or("drawing-store.mutation-clone-byte-overflow")?;
    }
    if let Some(paint) = value.paint.as_ref() {
        let paint = drawing_fill_clone_work_totals(paint)?;

````

Search `H` for other code that walks `stroke.dash` (the layer clone authority, `H/🧪️tests/📋️native-owner/🟦️.ts`) and give the profile the same treatment.


## 7. SQLite

`S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` — no presence column: a valid profile has rows. The new table changes the database schema of every export; rows of profile-free documents stay unchanged

Find:
````
CREATE TABLE draw_stroke_dash(id INTEGER PRIMARY KEY, stroke INTEGER NOT NULL REFERENCES draw_stroke(id), ordinal INTEGER NOT NULL, value INTEGER NOT NULL REFERENCES draw_scalar(id));

````
Replace with:
````
CREATE TABLE draw_stroke_dash(id INTEGER PRIMARY KEY, stroke INTEGER NOT NULL REFERENCES draw_stroke(id), ordinal INTEGER NOT NULL, value INTEGER NOT NULL REFERENCES draw_scalar(id));
CREATE TABLE draw_stroke_width_stop(id INTEGER PRIMARY KEY, stroke INTEGER NOT NULL REFERENCES draw_stroke(id), ordinal INTEGER NOT NULL, position INTEGER NOT NULL REFERENCES draw_scalar(id), left_factor INTEGER NOT NULL REFERENCES draw_scalar(id), right_factor INTEGER NOT NULL REFERENCES draw_scalar(id));

````

`S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`

Find:
````
("draw_stroke_dash",4),
````
Replace with:
````
("draw_stroke_dash",4),("draw_stroke_width_stop",6),
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` — use the count found, plus one

Find:
````
const TABLES:[(&str,usize);39]
````
Replace with:
````
const TABLES:[(&str,usize);40]
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` — write

Find:
````
p.insert("draw_stroke_dash",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::Integer(value)])?;}}
````
Replace with:
````
p.insert("draw_stroke_dash",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::Integer(value)])?;}}if let Some(stops)=&v.width_profile{p.check_rows(stops.len())?;for(i,stop)in stops.iter().enumerate(){let(at,left,right)=(scalar(p,stop.at)?,scalar(p,stop.left)?,scalar(p,stop.right)?);p.insert("draw_stroke_width_stop",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::Integer(at),Cell::Integer(left),Cell::Integer(right)])?;}}
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` — read; import `WidthStop`

Find:
````
Some(StrokeStyle{miter_limit,dash_offset,align,start_arrow,end_arrow,
````
Replace with:
````
let mut stops=semio_framework_value_persistent::list::PagedList::<WidthStop,{usize::MAX}>::default();for row in self.list("draw_stroke_width_stop",id,1,2)?{stops.push(WidthStop{at:self.real(row,3)?,left:self.real(row,4)?,right:self.real(row,5)?});}let width_profile=(!stops.is_empty()).then_some(stops);Some(StrokeStyle{width_profile,miter_limit,dash_offset,align,start_arrow,end_arrow,
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` — write; follow how `put` numbers row ids

Find:
````
for(let i=0;i<dash.length;i++)await put("stroke_dash",[id,BigInt(i),await scalar(dash[i])]);}
````
Replace with:
````
for(let i=0;i<dash.length;i++)await put("stroke_dash",[id,BigInt(i),await scalar(dash[i])]);}if(v.widthProfile!==undefined){const stops=array(v.widthProfile);p.checkRowsAdditional(stops.length);for(let i=0;i<stops.length;i++){const stop=object(stops[i]);await put("stroke_width_stop",[id,BigInt(i),await scalar(stop.at),await scalar(stop.left),await scalar(stop.right)]);}}
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` — read

Find:
````
for(const row of await list("stroke_dash",id))dash.push(scalar(row,3));stroke.dash=dash;}
````
Replace with:
````
for(const row of await list("stroke_dash",id))dash.push(scalar(row,3));stroke.dash=dash;}const stops=[];for(const row of await list("stroke_width_stop",id))stops.push({at:scalar(row,3),left:scalar(row,4),right:scalar(row,5)});if(stops.length)stroke.widthProfile=stops;
````

`S/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` line 83: add `"stroke_width_stop"` after `"stroke_dash"` in `names`.


## 8. Clipboard

`S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs`

Find:
````
if let Some(value)=&value.paint{fields.push("paint",Fill(value));}
````
Replace with:
````
if let Some(value)=&value.paint{fields.push("paint",Fill(value));}if let Some(value)=&value.width_profile{fields.push("widthProfile",WidthStops(value));}
````

`S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs`

Find:
````
        Stop(value)=>fields!["offset"=>Number(value.offset),"color"=>Vector(&value.color)],

````
Replace with:
````
        Stop(value)=>fields!["offset"=>Number(value.offset),"color"=>Vector(&value.color)],
        WidthStop(value)=>fields!["at"=>Number(value.at),"left"=>Number(value.left),"right"=>Number(value.right)],

````

`S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs`

Find:
````
Stop(&'a semio_s_artifact_draw_drawing_model::GradientStop),
````
Replace with:
````
Stop(&'a semio_s_artifact_draw_drawing_model::GradientStop),WidthStop(&'a semio_s_artifact_draw_drawing_model::WidthStop),WidthStops(&'a PagedList<semio_s_artifact_draw_drawing_model::WidthStop,{usize::MAX}>),
````

`S/✏️editor/📋️clipboard/🛫️encode/🦀️.rs`

Find:
````
Stops(value)=>Stop(value.get(index).ok_or_else(absent)?),
````
Replace with:
````
Stops(value)=>Stop(value.get(index).ok_or_else(absent)?),WidthStops(value)=>WidthStop(value.get(index).ok_or_else(absent)?),
````

In the same file, the length match near line 62 (`Layers(value)=>JsonWriteNode::Array(value.len()),…`) gets `WidthStops(value)=>JsonWriteNode::Array(value.len()),`; add the variant to any other exhaustive list of array views.

`S/✏️editor/📋️clipboard/🛬️decode/🦀️.rs`

Find:
````
Stops,PaintStops,Dash,
````
Replace with:
````
Stops,PaintStops,Dash,WidthProfile,
````

`S/✏️editor/📋️clipboard/🛬️decode/🦀️.rs` — stripped like `dash`: 64 stops exceed the 128-value bound of the layer decode

Find:
````
self.strip(path,stroke,"dash",Kind::Dash,control)?;
````
Replace with:
````
self.strip(path,stroke,"dash",Kind::Dash,control)?;self.strip(path,stroke,"widthProfile",Kind::WidthProfile,control)?;
````

`S/✏️editor/📋️clipboard/🛬️decode/🦀️.rs`

Find:
````
Kind::Dash=>{append(layer_base_mut(node).attributes.stroke.as_mut().ok_or_else(invalid)?.dash.as_mut().ok_or_else(invalid)?,value,control)?;},

````
Replace with:
````
Kind::Dash=>{append(layer_base_mut(node).attributes.stroke.as_mut().ok_or_else(invalid)?.dash.as_mut().ok_or_else(invalid)?,value,control)?;},
                    Kind::WidthProfile=>{append(layer_base_mut(node).attributes.stroke.as_mut().ok_or_else(invalid)?.width_profile.as_mut().ok_or_else(invalid)?,value,control)?;},

````

`S/✏️editor/📋️clipboard/🟦️.ts` copies attributes generically; its `🧬️schema/🔣️.json` needs the property only if it spells strokes out.


## 9. All-fields fixture

`S/🧪️tests/🧫️fixtures/🧾️all-fields/🔣️.json` — carried by guard, validation, SQLite and clipboard; its digests and counts change

Find:
````
"dashOffset": 1.5,
````
Replace with:
````
"dashOffset": 1.5,
      "widthProfile": [{ "at": 0, "left": 1, "right": 0.5 }, { "at": 1, "left": 0, "right": 2 }],
````


## 10. Tests that prove it

- `an_absent_width_profile_keeps_canonical_bytes` in `S/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`: the existing dashed stroke and one gradient stroke encode to the literals captured before the edit (binary and, in `📝️text/📸️snapshot/🧪️tests`, text).
- `an_absent_width_profile_keeps_the_stroke_digest` in `H/🧪️tests/🔬️retained-mutation-authority/🔏️digest-laws/🦀️.rs`: the same for the semantic digest; add a row that two strokes differing only in one stop have different digests.
- `a_width_profile_round_trips` next to the first: a gradient stroke with two stops through text and binary.
- `the_width_profile_module_and_the_validator_agree`: every `validation` row of the module fixture, put on the all-fields stroke, is accepted or refused by the document validator (Rust and TS).

## 11. Other places that handle `dashOffset`
| Place | Edit | Why |
|---|---|---|
| PDF import `…/📖️pdf/🔖️1.7/✳️any/📄️document/{🦀️.rs:421,🟦️.ts:272}` | Rust literal only (§5) | a PDF has no width profile |
| PDF export `…/📖️pdf/🔖️1.4/✳️any/🧵️write/{🦀️.rs:376,🎟️work/🟦️.ts:257}` | none | reads the scene plan: gets the outline |
| EPS export `…/📜️eps/🔖️3.0/✳️any/🧵️write/{🦀️.rs:619,🟦️.ts:348}` | none | reads the scene plan: gets the outline |
| `G/🎯️picking/🎨️paint` | none | its stroke comes from a plan node, which carries no profiled stroke |
| `SC/🧵️mounted/📃scene-json-source/🎨️paint-fields` | none in this batch | a profiled stroke never reaches the JSON of a finished plan; `🧵️plan-outlines.md` §4 adds the field for plans before decoration |

**Why the writers get a finished outline** (needs `decorated()` from this batch):
- Rust: a decorated node's stroke is taken out (`SC/🎀️decoration/🦀️.rs:602`, `stroke.take()`), and the node that paints the outline is built with `stroke: None` (`:658`). `decorated` is `stroke.decorated()` (`:510-511`), and the vector job runs the phase before it hands the plan on (`SC/📋️prepare/🦀️.rs:574-580`).
- TypeScript: `SC/🎀️decoration/🟦️.ts:98` appends the base node with `stroke:null`; `:105` builds the outline node with `stroke:null`.
- All three steps of the profile fallback happen inside that one job after the stroke was taken: fine and thinned go through `ProfileJob`, plain through the existing outline kernel with a style that has no profile field (`DecorationJob::style`). So no node ever carries a profiled stroke beside or instead of its outline.
- Until `🧵️plan-outlines.md` §4 is applied, decoration ignores the profile and outlines the plain stroke.

**Bounds from the stroke width** (`width · max(miter limit, …)` in the SVG, PDF and EPS writers, `width / 2` in `SC/👁️view/🦀️.rs:100` and `SC/🧵️mounted/🖼framing-work/🦀️.rs:29`, export canvas growth in `S/🚪️io/📤️export/📦️owned/🦀️.rs:71`): all read plan nodes after decoration, where a profiled stroke is gone and its extent is in the outline's segments. No place needs the largest factor.
