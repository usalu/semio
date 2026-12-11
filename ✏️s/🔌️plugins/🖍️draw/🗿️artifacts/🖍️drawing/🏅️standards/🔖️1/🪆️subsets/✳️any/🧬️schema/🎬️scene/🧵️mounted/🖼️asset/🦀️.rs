//! 🖼️ Raster source work is admitted and read only through the exact mounted visual.
use super::{with_display_query,AppRenderOperationContext,SceneIdentity};
use semio_s_artifact_draw_drawing_scene::asset::{PreparedRasterSourceWork,PreparedRasterUri};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned;

#[derive(Clone,Copy)]
struct Stamp{source:SceneIdentity,build:u64,index:usize,address:usize}
impl Stamp{fn matches(self,source:SceneIdentity,build:u64,address:usize)->bool{self.source.matches(source)&&self.build==build&&self.address==address}}
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

/// 🧵️ The lease and encoding remain private to the visual that admitted them.
pub struct MountedRasterSourceWork{stamp:Stamp,work:PreparedRasterSourceWork}
impl MountedRasterSourceWork{
 pub fn admission_copy_bytes()->usize{PreparedRasterSourceWork::admission_copy_bytes()+std::mem::size_of::<Stamp>()}
 pub fn output_copy_bytes()->usize{PreparedRasterSourceWork::output_copy_bytes()+std::mem::size_of::<Stamp>()}
 pub fn failure(&self)->Option<&ValueError>{self.work.failure()}
 pub fn output_ready(&self)->bool{self.work.output_ready()}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.work.demands(body)}
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.work.advance(body,effect)}
 pub fn cancel(&mut self){self.work.cancel()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.work.close_demands(body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{self.work.close_step(body,effect)}
 pub fn terminal_is_empty(&self)->bool{self.work.terminal_is_empty()}
}

/// 🔐️ The encoded owner carries the visual build that produced it; use `with_uri` to read it.
pub struct MountedRasterUri{stamp:Stamp,uri:PreparedRasterUri}
impl RetireOwned for MountedRasterUri{
 type RetirementCursor=<PreparedRasterUri as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.uri.retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}

/// 🎟️ Admits a raster lease only from an exact, ready mounted scene.
pub fn admit(render:AppRenderOperationContext,index:usize,maximum_png_bytes:usize,maximum_uri_bytes:usize,grant:RetainedCloneGrant)->Option<RetainedWorkOutcome<Option<(MountedRasterSourceWork,RetainedCloneProgress)>>>{
 with_display_query(render,|query|{let Some(asset)=query.scene.plan.assets.get(index)else{return RetainedWorkOutcome{result:Err(fault("drawing.mounted-raster-index")),work:0}};if grant.maximum_items<4||grant.maximum_copy_bytes<MountedRasterSourceWork::admission_copy_bytes()||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}let stamp=Stamp{source:query.source,build:query.build,index,address:std::ptr::from_ref(asset.image.as_ref()) as usize};let turn=PreparedRasterSourceWork::admit(query.source,index,asset,maximum_png_bytes,maximum_uri_bytes,grant);let units=turn.work;match turn.result{Err(error)=>RetainedWorkOutcome{result:Err(error),work:units},Ok(None)=>RetainedWorkOutcome{result:Ok(None),work:units},Ok(Some((work,mut progress)))=>{progress.copied_items+=1;progress.copied_bytes+=std::mem::size_of::<Stamp>();RetainedWorkOutcome{result:Ok(Some((MountedRasterSourceWork{stamp,work},progress))),work:units+1}}}})
}

/// 📤️ Rechecks the mounted build and its original raster before moving completed bytes.
pub fn take(render:AppRenderOperationContext,work:&mut MountedRasterSourceWork,grant:RetainedCloneGrant)->Option<RetainedWorkOutcome<Option<(MountedRasterUri,RetainedCloneProgress)>>>{
 with_display_query(render,|query|{let stamp=work.stamp;let current=query.scene.plan.assets.get(stamp.index).is_some_and(|asset|stamp.matches(query.source,query.build,std::ptr::from_ref(asset.image.as_ref()) as usize)&&work.work.source().is_some_and(|source|std::ptr::eq(source,asset.image.as_ref())));if !current{return RetainedWorkOutcome{result:Err(fault("drawing.mounted-raster-source-changed")),work:0}}if grant.maximum_items<3||grant.maximum_copy_bytes<MountedRasterSourceWork::output_copy_bytes()||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}let turn=work.work.take_output(query.source,stamp.index,grant);let units=turn.work;match turn.result{Err(error)=>RetainedWorkOutcome{result:Err(error),work:units},Ok(None)=>RetainedWorkOutcome{result:Ok(None),work:units},Ok(Some((uri,mut progress)))=>{progress.copied_items+=1;progress.copied_bytes+=std::mem::size_of::<Stamp>();RetainedWorkOutcome{result:Ok(Some((MountedRasterUri{stamp,uri},progress))),work:units+1}}}})
}

/// 👁️ Lends URI bytes only while the same complete visual and source asset remain mounted.
pub fn with_uri<R>(render:AppRenderOperationContext,uri:&MountedRasterUri,body:impl FnOnce(&semio_framework_value::paged::PagedBytes<{usize::MAX}>)->R)->Option<R>{
 with_display_query(render,|query|{let stamp=uri.stamp;let current=query.scene.plan.assets.get(stamp.index).is_some_and(|asset|stamp.matches(query.source,query.build,std::ptr::from_ref(asset.image.as_ref()) as usize));let bytes=current.then(||uri.uri.bytes(query.source,stamp.index)).flatten();bytes.map(body)}).flatten()
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
