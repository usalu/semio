import sys;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
D="semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone"
types='''/// 🖼️ The rectangle of document space that export and composite cover, in document pixels.
#[derive(Clone, Copy, Debug, PartialEq, '''+D+''')]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterCanvas {
    pub x: f64,
    pub y: f64,
    pub width: u32,
    pub height: u32,
}

impl Default for RasterCanvas {
    fn default() -> Self {
        Self::centered(512, 512)
    }
}

impl RasterCanvas {
    /// 🎯️ A canvas of the given size around the document origin, where a new layer is centred.
    pub fn centered(width: u32, height: u32) -> Self {
        Self { x: -f64::from(width) / 2.0, y: -f64::from(height) / 2.0, width, height }
    }

    /// 🚧️ Refuses an origin or extent no compositor can cover.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.x.is_finite() || !self.y.is_finite() || self.x.abs() > RASTER_MAXIMUM_COORDINATE || self.y.abs() > RASTER_MAXIMUM_COORDINATE {
            return Err("raster-canvas-origin");
        }
        semio_framework_pixels::compositing::validate_canvas(self.width, self.height).map(|_| ()).map_err(|_| "raster-canvas-extent")
    }
}

/// 📏️ The direction of a guide line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterGuideAxis {
    #[default]
    #[dsl(key = "horizontal")]
    Horizontal,
    #[dsl(key = "vertical")]
    Vertical,
}

/// 📐️ One guide line: a horizontal guide lies at `y = position`, a vertical one at `x = position`.
#[derive(Clone, Copy, Debug, PartialEq, '''+D+''')]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterGuide {
    pub axis: RasterGuideAxis,
    pub position: f64,
}

/// 🧮️ The most guides one document holds.
pub const RASTER_MAXIMUM_GUIDES: usize = 256;
/// 🧭️ The farthest a canvas origin or a guide lies from the document origin.
pub const RASTER_MAXIMUM_COORDINATE: f64 = 1_000_000.0;

/// 🚧️ Refuses a guide list that is too long or holds a position out of range.
pub fn validate_raster_guides(guides: &[RasterGuide]) -> Result<(), &'static str> {
    if guides.len() > RASTER_MAXIMUM_GUIDES {
        return Err("raster-guide-count");
    }
    if guides.iter().all(|guide| guide.position.is_finite() && guide.position.abs() <= RASTER_MAXIMUM_COORDINATE) { Ok(()) } else { Err("raster-guide-position") }
}

'''
field='''        #[value(default)]
        locked: bool,
'''
edit("🧬️schema/📐️layer-model/🦀️.rs",
 ("pub fn default_true() -> bool {\n    true\n}\n","pub fn default_true() -> bool {\n    true\n}\n\npub fn is_false(value: &bool) -> bool {\n    !*value\n}\n"),
 ("#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[value(rename_all = \"camelCase\")]\n#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]\npub struct RasterCamera {",
  types+"#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[value(rename_all = \"camelCase\")]\n#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]\npub struct RasterCamera {"),
 (field, field+'''        #[value(default, skip_serializing_if = "is_false")]
        clipping: bool,
''',3))

edit("🧬️schema/📸️snapshot/🦀️.rs",
 ("use crate::{RasterAssetChild, RasterLayerNode, RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};","use crate::{RasterAssetChild, RasterCanvas, RasterGuide, RasterLayerNode, RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};"),
 ('''    pub title: Option<String>,
    #[state(artifact)]
''','''    pub title: Option<String>,
    #[state(artifact)]
    pub canvas: RasterCanvas,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub guides: Vec<RasterGuide>,
    #[state(artifact)]
'''),
 ("title: _, layers, mut assets } = snapshot;","title: _, canvas: _, guides: _, layers, mut assets } = snapshot;"),
 ("title: _, layers, mut assets } = artifact;","title: _, canvas: _, guides: _, layers, mut assets } = artifact;"),
 ("title: None, layers: Vec::new()","title: None, canvas: RasterCanvas::default(), guides: Vec::new(), layers: Vec::new()"))

edit("🧬️schema/🦀️.rs",
 ('''    pub title: Option<String>,
    #[state(artifact)]
    pub layers''','''    pub title: Option<String>,
    #[state(artifact)]
    pub canvas: RasterCanvas,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub guides: Vec<RasterGuide>,
    #[state(artifact)]
    pub layers'''),
 ("title: None, layers: Vec::new()","title: None, canvas: RasterCanvas::default(), guides: Vec::new(), layers: Vec::new()"),
 ("title: self.title.clone(), layers","title: self.title.clone(), canvas: self.canvas, guides: self.guides.clone(), layers"),
 ("title: snapshot.title, layers","title: snapshot.title, canvas: snapshot.canvas, guides: snapshot.guides, layers"),
 ("        self.title = snapshot.title;\n","        self.title = snapshot.title;\n        self.canvas = snapshot.canvas;\n        self.guides = snapshot.guides;\n"))

# layer helpers: clone keeps the flag, new layers do not clip
p="🧬️schema/🌳️layer-tree-helpers/🦀️.rs"
s=open(p).read()
s=s.replace("name, visible, locked, opacity, blend_mode,","name, visible, locked, clipping, opacity, blend_mode,")
s=s.replace("locked: *locked,\n","locked: *locked,\n            clipping: *clipping,\n")
s=s.replace("visible: true, locked: false,","visible: true, locked: false, clipping: false,")
open(p,"w").write(s)

edit("🧬️schema/🧬️mutations/📤️ungroup-layer/🦀️.rs",
 ("visible, locked, opacity, blend_mode, transform, mask, children }","visible, locked, clipping, opacity, blend_mode, transform, mask, children }"),
 ("locked: *locked, opacity","locked: *locked, clipping: *clipping, opacity"))
