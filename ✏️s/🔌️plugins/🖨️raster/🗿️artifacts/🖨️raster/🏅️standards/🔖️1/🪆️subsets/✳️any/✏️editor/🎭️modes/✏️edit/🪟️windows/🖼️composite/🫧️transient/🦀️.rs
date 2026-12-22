//! 🫧️ Ephemeral local-only state of ONE exact raster Composite window: the brush or eraser stroke in flight. A streamed
//! stroke spans many dispatches (one per pointer batch), so its tool state — the statechart configuration, the minted
//! `TransactionRef` and the provisional `paint-stroke` leaf, its earlier samples in sealed pages shared by reference —
//! lives here between them, and the window paints the committed document with that stroke applied. No document
//! transaction is open meanwhile. Tool state is never config and never history; only the committed leaf is
//! (design §5, §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).

use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_value::retirement::arc_custody::ArcLease;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::{PaintStroke,RasterStrokePoint,RASTER_STROKE_MAXIMUM_LEAF_POINTS};
use std::mem::size_of;
use std::sync::Arc;

/// 📄️ The samples an open stroke gathers before it seals them into a page: a tick copies fewer than this many earlier
/// samples, however long the stroke is.
pub const RASTER_STROKE_PAGE_POINTS:usize=512;

/// 📑️ One sealed run of an open stroke's samples, shared by reference between the window states that hold it.
#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub struct RasterStrokePage{pub points:ArcLease<Vec<RasterStrokePoint>>}
impl RasterStrokePage{
    pub fn new(points:Vec<RasterStrokePoint>)->Self{Self{points:ArcLease::new(Arc::new(points))}}
    pub fn samples(&self)->&[RasterStrokePoint]{match self.points.get(){Ok(points)=>points,Err(_)=>&[]}}
}
impl PartialEq for RasterStrokePage{fn eq(&self,other:&Self)->bool{self.points.addr()==other.points.addr()||self.samples()==other.samples()}}
impl semio_framework_value::ToValue for RasterStrokePage{fn to_value(&self)->semio_framework_value::DslValue{semio_framework_value::ToValue::to_value(&self.samples().to_vec())}}
impl semio_framework_value::FromValue for RasterStrokePage{fn from_value(value:semio_framework_value::DslValue)->Result<Self,semio_framework_value::ValueError>{<Vec<RasterStrokePoint> as semio_framework_value::FromValue>::from_value(value).map(Self::new)}}

#[derive(Clone,Debug,semio_framework_value::RetireOwned)]
pub struct RasterStrokePreview{pub base_revision:[u8;32],pub snapshot:ArcLease<semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot>}
impl PartialEq for RasterStrokePreview{fn eq(&self,other:&Self)->bool{self.base_revision==other.base_revision&&self.snapshot.addr()==other.snapshot.addr()}}
impl semio_framework_value::ToValue for RasterStrokePreview{fn to_value(&self)->semio_framework_value::DslValue{semio_framework_value::DslValue::object(vec![("baseRevision".into(),semio_framework_value::ToValue::to_value(&self.base_revision)),("ready".into(),semio_framework_value::ToValue::to_value(&true))])}}
impl semio_framework_value::FromValue for RasterStrokePreview{fn from_value(_value:semio_framework_value::DslValue)->Result<Self,semio_framework_value::ValueError>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"stroke preview requires its original retained semantic candidate"))}}

//#region 🔖️State
/// 🖌️ A window's in-flight stroke: the press it follows, the statechart configuration by stable ids, the admission seed
/// the transaction was minted under, its `TransactionRef`, and the typed provisional `paint-stroke` leaf whose `points`
/// are the samples after the sealed `pages`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct RasterStrokeToolState {
    pub gesture: String,
    pub states: Vec<String>,
    pub authoring_seed: semio_framework_value::SharedUtf8,
    pub transaction: protocol::TransactionRef,
    pub stroke: PaintStroke,
    #[value(default)]
    pub pages: Vec<RasterStrokePage>,
    /// 🛑️ Whether the stroke outgrew [`RASTER_STROKE_MAXIMUM_LEAF_POINTS`]: it holds no samples and every later tick and
    /// its release are refused, so no shortened stroke is ever committed.
    #[value(default)]
    pub refused: bool,
    #[value(default)]
    pub preview:Option<RasterStrokePreview>,
}

impl RasterStrokeToolState {
    /// 🔢️ Every sample of the stroke, sealed and not.
    pub fn point_count(&self)->usize{self.pages.iter().map(|page|page.samples().len()).sum::<usize>()+self.stroke.points.len()}
    /// 📍️ The sample the next tick continues from.
    pub fn last_point(&self)->Option<RasterStrokePoint>{self.stroke.points.last().or_else(||self.pages.last().and_then(|page|page.samples().last())).copied()}
    /// 🧱️ The whole stroke as one leaf, copied at once.
    pub fn leaf(&self)->PaintStroke{
        let mut points=Vec::with_capacity(self.point_count());
        for page in &self.pages{points.extend_from_slice(page.samples());}
        points.extend_from_slice(&self.stroke.points);
        PaintStroke{points,..self.stroke.clone()}
    }
    /// 📑️ Seals the unsealed samples into a page once they fill one.
    pub fn seal(&mut self){if self.stroke.points.len()>=RASTER_STROKE_PAGE_POINTS{self.pages.push(RasterStrokePage::new(std::mem::take(&mut self.stroke.points)));}}
}

/// 🫧️ The Composite window's transient partition: the stroke in flight (`None` at rest) and the press the window last
/// closed, so a late tick of a committed or cancelled stroke leaves zero trace. Boxed: a gesture state exceeds the
/// ephemeral ownership transfer's inline bound.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct RasterCompositeWindowTransient {
    pub stroke: Option<Box<RasterStrokeToolState>>,
    pub closed: Option<String>,
}

semio_framework_value::artifact_retire_struct!(RasterStrokeToolState { gesture, states, authoring_seed, transaction, stroke, pages, refused, preview });
semio_framework_value::artifact_retire_struct!(RasterCompositeWindowTransient { stroke, closed });
//#endregion 🔖️State

//#region 🔖️Owner
semio_plugin::transient_root! {
    state: RasterCompositeWindowTransient,
    mutation: RasterCompositeWindowTransientMutation,
    diff: RasterCompositeWindowTransientDiff,
    owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Raster Composite Window Transient",
    payload_schema: "raster.compositewindowtransient",
    envelope: "s.raster.raster.compositewindowtransient",
    extension: "rastercompositewindowtransient",
    fields: { stroke: Option<Box<RasterStrokeToolState>>, closed: Option<String> },
}

impl RasterCompositeWindowTransientMutation{
    pub fn footprint(&self)->Result<protocol::one_item::ArtifactStoreOneItemFootprint,String>{
        let Self::Snapshot{transient}=self;let mut bytes=size_of::<RasterCompositeWindowTransient>();
        if transient.closed.as_ref().is_some_and(|value|value.len()>4096){return Err("raster stroke closed identity exceeds its field bound".into());}
        bytes+=transient.closed.as_ref().map_or(0,String::capacity);
        if let Some(state)=transient.stroke.as_ref(){
            let leaf=&state.stroke;
            if state.gesture.len()>4096||state.authoring_seed.len()>4096||state.transaction.id.len()>64||state.transaction.tool.len()>4096||state.states.len()>2||state.states.iter().any(|state|state.len()>64)||leaf.layer_id.len()>4096||leaf.target.len()>16||leaf.tool.len()>16||leaf.points.len()>=RASTER_STROKE_PAGE_POINTS||leaf.points.capacity()>semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RASTER_STROKE_MAXIMUM_POINTS||state.pages.len()>RASTER_STROKE_MAXIMUM_LEAF_POINTS/RASTER_STROKE_PAGE_POINTS||state.point_count()>RASTER_STROKE_MAXIMUM_LEAF_POINTS||leaf.brush.color.len()!=4||leaf.brush.color.capacity()>4{return Err("raster stroke transient exceeds its typed field bounds".into());}
            bytes+=size_of::<RasterStrokeToolState>()+state.gesture.capacity()+state.authoring_seed.original_allocation_bytes()+state.transaction.id.capacity()+state.transaction.tool.capacity()+state.states.capacity()*size_of::<String>()+state.states.iter().map(String::capacity).sum::<usize>()+leaf.layer_id.capacity()+leaf.target.capacity()+leaf.tool.capacity()+leaf.points.capacity()*size_of::<RasterStrokePoint>()+state.pages.capacity()*size_of::<RasterStrokePage>()+leaf.brush.color.capacity()*size_of::<f64>();
        }
        let footprint=protocol::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(bytes);footprint.is_admissible().then_some(footprint).ok_or_else(||"raster stroke transient exceeds its physical root envelope".into())
    }
    pub fn into_state(self)->RasterCompositeWindowTransient{let Self::Snapshot{transient}=self;transient}
}

semio_plugin::window_transient_registry! {
    state: RasterCompositeWindowTransient,
    mutation: RasterCompositeWindowTransientMutation,
    windows: {
        RasterCompositeWindowTransientOwner => super::RASTER_PLAY_WINDOW_COMPOSITE,
    },
}
//#endregion 🔖️Owner

pub fn cached_stroke_preview<'a>(window:&'a RasterCompositeWindowTransient,base_revision:&[u8;32])->Option<&'a semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot>{let preview=window.stroke.as_deref()?.preview.as_ref()?;if preview.base_revision!=*base_revision{return None;}preview.snapshot.get().ok()}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
