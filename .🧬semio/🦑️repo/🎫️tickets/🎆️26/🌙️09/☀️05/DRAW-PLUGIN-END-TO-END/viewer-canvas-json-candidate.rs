//! 🖼️ Candidate: one fully owned, incrementally validated multi-image canvas JSON output.
use super::{fault,UriText};
use semio_framework_pack_json::{JsonBorrowedWriteCursor,JsonWriteNode,JsonWriteSource};
use semio_framework_value::{DslValue,NativeEncodeControl,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,retirement::RetireOwned};
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity,preparation::DocumentScenePlan,raster::RasterSceneAsset};

/// 🎟️ One image URI remains paired with its exact admitted scene asset.
pub struct BoundImage{uri:UriText}
impl BoundImage{
 pub fn admit(uri:PreparedRasterUri,identity:SceneIdentity,index:usize,asset:&RasterSceneAsset,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(Option<ValueError>,PreparedRasterUri)>{
  if grant.maximum_items==0||grant.maximum_copy_bytes<std::mem::size_of::<Self>()||grant.maximum_depth==0{return Err((None,uri))}
  if !uri.matches_asset(identity,index,asset){return Err((Some(fault("drawing.viewer.image-source-mismatch")),uri))}
  Ok((Self{uri:UriText{identity,index,uri}},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
}
impl RetireOwned for BoundImage{
 type RetirementCursor=<PreparedRasterUri as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.uri.uri.retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}

/// 🗺️ Direct indices avoid building an unmetered per-record lookup during writing.
#[derive(Clone,Copy)]
pub struct ImageBinding{pub image_field:usize,pub asset_field:usize,pub uri:usize}
semio_framework_value::artifact_retire_leaf!(ImageBinding);
#[derive(Clone,Copy)]
enum Scan{Record,Asset{uri:usize,next:usize,offset:usize}}

struct CanvasSource<'a>{records:&'a DslValue,bindings:&'a[Option<ImageBinding>],images:&'a[BoundImage]}
impl JsonWriteSource for CanvasSource<'_>{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{
  if let [record,image,asset]=path{if let Some(Some(binding))=self.bindings.get(*record){if *image==binding.image_field&&*asset==binding.asset_field{
   return self.images.get(binding.uri).map(|value|JsonWriteNode::NativeString(&value.uri)).ok_or_else(||fault("drawing.viewer.image-binding-missing"));
  }}}
  self.records.node_at_path(path)
 }
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{
  if let [record,image]=path{if let Some(Some(binding))=self.bindings.get(*record){if *image==binding.image_field&&index==binding.asset_field{return Ok("src")}}}
  self.records.object_key_at_path(path,index)
 }
}

/// 📤️ The complete private scene remains owned until its full JSON output moves.
pub struct ViewerCanvasJson{records:DslValue,images:Vec<BoundImage>,bindings:Vec<Option<ImageBinding>>,identity:SceneIdentity,build:u64,plan:usize,at:usize,scan:Scan,writer:JsonBorrowedWriteCursor,cancelled:bool,published:bool,last:RetainedCloneProgress,work:u64}
impl ViewerCanvasJson{
 /// 🎟️ Moves pre-funded scene records, bindings and URI owners without scanning or allocating.
 pub fn admit(records:DslValue,images:Vec<BoundImage>,bindings:Vec<Option<ImageBinding>>,identity:SceneIdentity,build:u64,plan:&DocumentScenePlan,maximum_bytes:usize,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(Option<ValueError>,DslValue,Vec<BoundImage>,Vec<Option<ImageBinding>>)>{
  if grant.maximum_items==0||grant.maximum_copy_bytes<std::mem::size_of::<Self>()||grant.maximum_depth==0{return Err((None,records,images,bindings))}
  if !identity.matches(identity)||build==0||maximum_bytes==0||!matches!(&records,DslValue::Array(items) if items.len()==bindings.len()){return Err((Some(fault("drawing.viewer.canvas-source-mismatch")),records,images,bindings))}
  let mut writer=JsonBorrowedWriteCursor::new();writer.set_output_ceiling(maximum_bytes);
  Ok((Self{records,images,bindings,identity,build,plan:std::ptr::from_ref(plan) as usize,at:0,scan:Scan::Record,writer,cancelled:false,published:false,last:Default::default(),work:0},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
 fn source(&self)->CanvasSource<'_>{CanvasSource{records:&self.records,bindings:&self.bindings,images:&self.images}}
 fn check(&self,identity:SceneIdentity,build:u64,plan:&DocumentScenePlan)->Result<(),ValueError>{
  if self.cancelled||self.published||!self.identity.matches(identity)||self.build!=build||self.plan!=std::ptr::from_ref(plan) as usize{return Err(fault("drawing.viewer.canvas-stale"))}Ok(())
 }
 fn image_fields(&self,at:usize)->Result<(&[(String,DslValue)],Option<usize>),ValueError>{
  let DslValue::Array(records)=&self.records else{return Err(fault("drawing.viewer.canvas-records"))};
  let Some(DslValue::Object(fields))=records.get(at)else{return Err(fault("drawing.viewer.canvas-record"))};
  if fields.len()>11{return Err(fault("drawing.viewer.canvas-record-shape"))}
  let mut image=None;for (index,(key,_)) in fields.iter().enumerate(){if key=="image"{if image.is_some(){return Err(fault("drawing.viewer.canvas-duplicate-image"))}image=Some(index)}}
  Ok((fields,image))
 }
 fn validate_one(&mut self,plan:&DocumentScenePlan)->Result<(),ValueError>{
  let binding=self.bindings[self.at];
  match self.scan{
   Scan::Record=>{
    let(fields,image)=self.image_fields(self.at)?;
    match(image,binding){
     (None,None)=>{self.at+=1;Ok(())},
     (Some(image),Some(binding)) if image==binding.image_field=>{
      let Some((_,DslValue::Object(parts)))=fields.get(image)else{return Err(fault("drawing.viewer.canvas-image"))};
      if parts.len()!=3||parts.iter().filter(|(key,_)|key=="width").count()!=1||parts.iter().filter(|(key,_)|key=="height").count()!=1||!matches!(parts.get(binding.asset_field),Some((key,DslValue::String(_))) if key=="assetId")||self.images.get(binding.uri).is_none(){return Err(fault("drawing.viewer.canvas-image"))}
      self.scan=Scan::Asset{uri:binding.uri,next:0,offset:0};Ok(())
     },
     _=>Err(fault("drawing.viewer.canvas-binding")),
    }
   },
   Scan::Asset{uri,next,offset}=>{
    let binding=binding.ok_or_else(||fault("drawing.viewer.canvas-binding"))?;
    let(fields,_)=self.image_fields(self.at)?;
    let DslValue::Object(parts)=&fields[binding.image_field].1 else{return Err(fault("drawing.viewer.canvas-image"))};
    let DslValue::String(id)=&parts[binding.asset_field].1 else{return Err(fault("drawing.viewer.canvas-image"))};
    let Some(asset)=plan.assets.get(next)else{return Err(fault("drawing.viewer.canvas-asset-missing"))};
    if asset.id.len()!=id.len()||offset<id.len()&&asset.id.as_bytes()[offset]!=id.as_bytes()[offset]{
     self.scan=Scan::Asset{uri,next:next+1,offset:0};
    }else if offset<id.len(){
     self.scan=Scan::Asset{uri,next,offset:offset+1};
    }else{
     let image=&self.images[uri];
     if image.uri.index!=next||!image.uri.uri.matches_asset(self.identity,next,asset){return Err(fault("drawing.viewer.canvas-asset-replaced"))}
     self.at+=1;self.scan=Scan::Record;
    }
    Ok(())
   },
  }
 }
 /// 📏️ Quotes either one bounded validation action or the next original writer action.
 pub fn demands(&self,identity:SceneIdentity,build:u64,plan:&DocumentScenePlan,copy:usize)->Result<RetirementDemand,ValueError>{
  self.check(identity,build,plan)?;
  if self.at<self.bindings.len(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Scan>()+std::mem::size_of::<usize>(),depth:1,..Default::default()})}
  self.writer.normal_step_demands_with_copy(&self.source(),copy)
 }
 /// ▶️ Pays one validation action or advances the original metered JSON writer.
 pub fn step(&mut self,identity:SceneIdentity,build:u64,plan:&DocumentScenePlan,maximum_units:usize,control:&mut NativeEncodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<String>,ValueError>{
  self.last=Default::default();self.work=0;self.check(identity,build,plan)?;
  if maximum_units==0{return Err(fault("drawing.viewer.canvas-work-quantum"))}
  if self.at<self.bindings.len(){
   let bytes=std::mem::size_of::<Scan>()+std::mem::size_of::<usize>();
   if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(None)}
   self.validate_one(plan)?;self.last=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};self.work=1;return Ok(None)
  }
  let source=CanvasSource{records:&self.records,bindings:&self.bindings,images:&self.images};
  let output=self.writer.step(&source,maximum_units,control,grant)?;
  self.last=self.writer.normal_step_progress();self.work=self.writer.last_turn_work();if output.is_some(){self.published=true}Ok(output)
 }
 pub fn last_turn_work(&self)->u64{self.work}
 pub fn normal_step_progress(&self)->RetainedCloneProgress{self.last}
 pub fn bind_original_turn(&mut self,settlement:&semio_framework_value::native_encoding::NativeEncodeEffectSettlement,extra:RetainedCloneProgress)->Result<(),ValueError>{if self.at<self.bindings.len()||self.cancelled||self.published{return Err(fault("drawing.viewer.canvas-writer-inactive"))}self.writer.bind_original_turn(settlement,extra)}
 pub fn acknowledge_posted_turn(&mut self,receipt:semio_framework_value::native_encoding::NativeEncodeEffectReceipt)->Result<(),(ValueError,semio_framework_value::native_encoding::NativeEncodeEffectReceipt)>{self.writer.acknowledge_posted_turn(receipt)}
 pub fn allocation_state_mut(&mut self)->(&mut Option<usize>,&mut Option<semio_framework_value::native_encoding::NativeEncodeAllocationProgress>,&mut Option<semio_framework_value::native_encoding::NativeEncodeAllocationOutcome>){self.writer.allocation_state_mut()}
 pub fn cancel(&mut self){self.cancelled=true}
}
impl RetireOwned for UriText{
 type RetirementCursor=<PreparedRasterUri as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.uri.retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
impl RetireOwned for ViewerCanvasJson{
 type RetirementCursor=<(DslValue,Vec<BoundImage>,Vec<Option<ImageBinding>>,JsonBorrowedWriteCursor) as RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{self.writer.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{(self.records,self.images,self.bindings,self.writer).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
