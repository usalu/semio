//! 📦 Ticket-only owned admission of one drawing-content replacement.
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,paged::{PagedUtf8,PagedMap},retirement::RetireOwned};
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_model::{DrawingArtboard,DrawingImageAsset,DrawingLayerNode,snapshot::DrawingSnapshot};
type Text=PagedUtf8<{usize::MAX}>;
/// 🆔 Imported document identifiers remain separately owned for controlled retirement.
pub struct ImportedIdentity{pub schema:Text,pub id:Text}
/// 🖼️ All authored content moves together and cannot change the bound document identity.
pub struct ReplaceDrawingContent{pub title:Option<Text>,pub layers:PagedList<DrawingLayerNode,{usize::MAX}>,pub assets:PagedMap<DrawingImageAsset,{usize::MAX}>,pub artboard:Option<DrawingArtboard>}
impl ReplaceDrawingContent{
 /// 🎟️ Moves the already funded imported snapshot, returning its identity owner separately.
 pub fn admit(snapshot:DrawingSnapshot,grant:RetainedCloneGrant)->Result<((Self,ImportedIdentity),RetainedCloneProgress),DrawingSnapshot>{
  let bytes=std::mem::size_of::<Self>()+std::mem::size_of::<ImportedIdentity>();
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err(snapshot)}
  let DrawingSnapshot{schema,id,title,layers,assets,artboard}=snapshot;
  Ok(((Self{title,layers,assets,artboard},ImportedIdentity{schema,id}),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 /// 🔁 Swaps complete already-owned content and returns the inverse in the same funded move.
 pub fn exchange(mut self,mut base:DrawingSnapshot,grant:RetainedCloneGrant)->Result<((DrawingSnapshot,Self),RetainedCloneProgress),(DrawingSnapshot,Self)>{
  let bytes=2*(std::mem::size_of::<Self>()+std::mem::size_of::<DrawingSnapshot>());
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err((base,self))}
  std::mem::swap(&mut self.title,&mut base.title);std::mem::swap(&mut self.layers,&mut base.layers);std::mem::swap(&mut self.assets,&mut base.assets);std::mem::swap(&mut self.artboard,&mut base.artboard);
  Ok(((base,self),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
}
impl RetireOwned for ImportedIdentity{
 type RetirementCursor=<(Text,Text) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{(self.schema,self.id).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
impl RetireOwned for ReplaceDrawingContent{
 type RetirementCursor=<(Option<Text>,PagedList<DrawingLayerNode,{usize::MAX}>,PagedMap<DrawingImageAsset,{usize::MAX}>,Option<DrawingArtboard>) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{(self.title,self.layers,self.assets,self.artboard).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
