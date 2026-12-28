//! 📜️ A language-neutral PDF page program: operators with operands plus the resources they name; twin of `🟦️.ts`.
use std::collections::BTreeMap;
use semio_s_artifact_draw_drawing_model::PathSegment;

/// 🔢️ One operand: a number, a name or a list.
#[derive(Clone,Debug,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(untagged))]
pub enum PdfArg {Number(f64),Name(String),List(Vec<PdfArg>)}

/// ✒️ One content-stream operator in PDF notation; `Tj` carries character codes, not bytes.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize))]
pub struct PdfOperator {pub op:String,#[cfg_attr(test,serde(default))] pub args:Vec<PdfArg>}

/// 🧮️ A PDF function of type 0, 2 or 3, or an array of functions (`functions` without `bounds`, type 5 here).
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfFunction {pub kind:u32,pub domain:Vec<f64>,pub range:Vec<f64>,pub c0:Vec<f64>,pub c1:Vec<f64>,pub n:f64,pub size:Vec<u32>,pub bits:u32,pub encode:Vec<f64>,pub decode:Vec<f64>,pub samples:Vec<u32>,pub functions:Vec<PdfFunction>,pub bounds:Vec<f64>}
/// 🧮️ The `kind` of an array of one-output functions.
pub const FUNCTION_ARRAY:u32=5;

/// 🌈️ A colour space; `family` is gray, rgb, cmyk, calgray, calrgb, lab, icc, indexed, separation, devicen or pattern.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfSpace {pub family:String,pub components:u32,pub base:Option<Box<PdfSpace>>,pub hival:u32,pub lookup:Vec<u8>,pub alternate:Option<Box<PdfSpace>>,pub tint:Option<PdfFunction>,pub range:Vec<f64>}

/// 🌗️ A shading dictionary; only axial (2) and radial (3) shadings become gradients.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfShade {pub kind:u32,pub color_space:PdfSpace,pub coords:Vec<f64>,pub domain:Vec<f64>,pub function:Option<PdfFunction>,pub extend:[bool;2],pub bbox:Option<[f64;4]>}

/// 🧱️ A pattern: tiling (1) or shading (2).
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfTile {pub kind:u32,pub shading:String,pub matrix:Option<[f64;6]>}

/// 🎛️ The graphics-state parameters that change the look of painted content.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfState {pub fill_alpha:Option<f64>,pub stroke_alpha:Option<f64>,pub blend_mode:Vec<String>,pub line_width:Option<f64>,pub line_cap:Option<u32>,pub line_join:Option<u32>,pub miter_limit:Option<f64>,pub dash:Option<(Vec<f64>,f64)>,pub soft_mask:bool,pub overprint:bool,pub font:Option<(String,f64)>,pub intent:Option<String>,pub flatness:Option<f64>,pub smoothness:Option<f64>,pub stroke_adjust:bool,pub alpha_is_shape:bool,pub text_knockout:Option<bool>,pub transfer:Option<String>,pub halftone:Option<String>,pub black_generation:Option<String>,pub undercolor_removal:Option<String>}

/// 🖼️ An image: packed samples, or the encoded bytes of the codec `encoding` names.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfRaster {pub width:u32,pub height:u32,pub bits:u32,pub color_space:Option<PdfSpace>,pub image_mask:bool,pub decode:Vec<f64>,pub data:Vec<u8>,pub encoding:String,pub soft_mask:Option<String>,pub mask:Option<String>,pub color_key:Vec<u32>,pub matte:bool,pub ocg:Option<String>}

/// 📦️ A form XObject with its own operators.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfForm {pub matrix:Option<[f64;6]>,pub bbox:[f64;4],pub operators:Vec<PdfOperator>,pub ocg:Option<String>,pub transparency:bool,pub isolated:bool,pub knockout:bool}

/// 🔤️ One character code of a font: advance in thousandths of the text size, outline in em units (y up).
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfGlyph {pub width:f64,pub text:Option<String>,pub space:bool,pub outline:Option<Vec<PathSegment>>}

/// 🔠️ The glyphs of one font that the page shows.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfFace {pub type3:bool,pub vertical:bool,pub glyphs:BTreeMap<u32,PdfGlyph>}

/// 👁️ An optional content group with its default visibility.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfLayerGroup {pub name:String,pub visible:bool}

/// 🏷️ A `/Properties` entry: an optional content group, or a membership dictionary.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfProperty {pub ocg:Option<String>,pub membership:bool}

/// 📚️ Every named resource the operators may refer to.
#[derive(Clone,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfResources {pub color_spaces:BTreeMap<String,PdfSpace>,pub ext_g_states:BTreeMap<String,PdfState>,pub shadings:BTreeMap<String,PdfShade>,pub patterns:BTreeMap<String,PdfTile>,pub images:BTreeMap<String,PdfRaster>,pub forms:BTreeMap<String,PdfForm>,pub fonts:BTreeMap<String,PdfFace>,pub properties:BTreeMap<String,PdfProperty>,pub ocgs:BTreeMap<String,PdfLayerGroup>}

/// 🧺️ The transparency group flags of the page itself.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default))]
pub struct PdfPageGroup {pub isolated:bool,pub knockout:bool}

/// 📄️ One chosen page of a document.
#[derive(Clone,Debug,PartialEq)]
#[cfg_attr(test,derive(serde::Deserialize),serde(default,rename_all="camelCase"))]
pub struct PdfPageProgram {pub pages:usize,pub page:usize,pub encrypted:bool,pub title:Option<String>,pub media_box:[f64;4],pub crop_box:Option<[f64;4]>,pub rotate:i32,pub user_unit:f64,pub annotations:usize,pub group:PdfPageGroup,pub operators:Vec<PdfOperator>,pub resources:PdfResources}
impl Default for PdfPageProgram {
    fn default()->Self {Self {pages:1,page:1,encrypted:false,title:None,media_box:[0.0,0.0,612.0,792.0],crop_box:None,rotate:0,user_unit:1.0,annotations:0,group:PdfPageGroup::default(),operators:Vec::new(),resources:PdfResources::default()}}
}

/// 🚫️ Why a PDF is refused as a whole.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PdfRefusal {Encrypted,Unreadable,PageOutOfRange,PageBox,TooManyOperators,TooManyLayers,TooManySegments,Cancelled,Unavailable}
impl PdfRefusal {
    /// 🔑️ The language-neutral code shared with the TypeScript twin and the fixtures.
    pub fn code(self)->&'static str {
        match self {Self::Encrypted=>"drawing.import.pdf-encrypted",Self::Unreadable=>"drawing.import.pdf-unreadable",Self::PageOutOfRange=>"drawing.import.pdf-page-out-of-range",Self::PageBox=>"drawing.import.pdf-page-box",Self::TooManyOperators=>"drawing.import.pdf-too-many-operators",Self::TooManyLayers=>"drawing.import.pdf-too-many-layers",Self::TooManySegments=>"drawing.import.pdf-too-many-segments",Self::Cancelled=>"drawing.import.pdf-cancelled",Self::Unavailable=>"drawing.import.pdf-unavailable"}
    }
}
