//! 🖼️ A funded JSON cursor projects one scene image without copying its URI into a value tree.
use semio_framework_pack_json::{JsonBorrowedWriteCursor,JsonWriteNode,JsonWriteSource};
use semio_framework_value::{DslValue,NativeEncodeControl,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,paged::Utf8Text,retirement::RetireOwned};
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity,raster::RasterSceneAsset};

fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}

struct UriText{identity:SceneIdentity,index:usize,uri:PreparedRasterUri}
impl Utf8Text for UriText{
 fn text_bytes(&self)->usize{self.uri.bytes(self.identity,self.index).map_or(0,|bytes|bytes.len())}
 fn text_chunk_count(&self)->usize{self.text_bytes().div_ceil(256)}
 fn text_chunk(&self,index:usize)->Option<&str>{
  let bytes=self.uri.bytes(self.identity,self.index)?;
  let start=index.checked_mul(256)?;
  let count=bytes.len().checked_sub(start)?.min(256);
  if count==0{return None}
  std::str::from_utf8(bytes.retained_bytes().contiguous_at(start)?.get(..count)?).ok()
 }
}

struct ImageSource<'a>{record:&'a DslValue,uri:&'a dyn Utf8Text,image:usize,asset_id:usize}
impl JsonWriteSource for ImageSource<'_>{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{
  if path==[self.image,self.asset_id]{return Ok(JsonWriteNode::NativeString(self.uri))}
  self.record.node_at_path(path)
 }
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{
  if path==[self.image]&&index==self.asset_id{return Ok("src")}
  self.record.object_key_at_path(path,index)
 }
}

/// 📤️ Keeps the original record and exact URI owner until a complete JSON record is moved.
pub struct ViewerImageJson{record:DslValue,uri:UriText,writer:JsonBorrowedWriteCursor,image:usize,asset_id:usize,cancelled:bool}
impl ViewerImageJson{
 /// 🎟️ Moves the original owners only after their wrapper and source identity are funded.
 pub fn admit(record:DslValue,uri:PreparedRasterUri,identity:SceneIdentity,index:usize,asset:&RasterSceneAsset,image:usize,asset_id:usize,maximum_bytes:usize,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(Option<ValueError>,DslValue,PreparedRasterUri)>{
  if grant.maximum_items==0||grant.maximum_copy_bytes<std::mem::size_of::<Self>()||grant.maximum_depth==0{return Err((None,record,uri))}
  let valid=uri.matches_asset(identity,index,asset)&&match &record{
   DslValue::Object(fields) if fields.len()<=11&&fields.iter().filter(|(key,_)|key=="image").count()==1=>match fields.get(image){
    Some((key,DslValue::Object(image_fields))) if key=="image"&&image_fields.len()==3&&image_fields.iter().filter(|(key,_)|key=="width").count()==1&&image_fields.iter().filter(|(key,_)|key=="height").count()==1=>matches!(image_fields.get(asset_id),Some((key,DslValue::String(value))) if key=="assetId"&&value==&asset.id),
    _=>false,
   },
   _=>false,
  };
  if !valid||maximum_bytes==0{return Err((Some(fault("drawing.viewer.image-source-mismatch")),record,uri))}
  let mut writer=JsonBorrowedWriteCursor::new();writer.set_output_ceiling(maximum_bytes);
  Ok((Self{record,uri:UriText{identity,index,uri},writer,image,asset_id,cancelled:false},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
 fn source(&self)->ImageSource<'_>{ImageSource{record:&self.record,uri:&self.uri,image:self.image,asset_id:self.asset_id}}
 /// 📏️ Quotes the next writer step without moving either original owner.
 pub fn demands(&self)->Result<RetirementDemand,ValueError>{if self.cancelled{return Err(fault("drawing.viewer.image-projection-cancelled"))}self.writer.normal_step_demands(&self.source())}
 pub fn demands_with_copy(&self,copy:usize)->Result<RetirementDemand,ValueError>{if self.cancelled{return Err(fault("drawing.viewer.image-projection-cancelled"))}self.writer.normal_step_demands_with_copy(&self.source(),copy)}
 /// ▶️ Advances the existing metered writer and publishes only its complete output.
 pub fn step(&mut self,maximum_units:usize,control:&mut NativeEncodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<String>,ValueError>{
  if self.cancelled{return Err(fault("drawing.viewer.image-projection-cancelled"))}
  let source=ImageSource{record:&self.record,uri:&self.uri,image:self.image,asset_id:self.asset_id};
  self.writer.step(&source,maximum_units,control,grant)
 }
 pub fn progress(&self)->(usize,bool){self.writer.progress()}
 pub fn last_turn_work(&self)->u64{self.writer.last_turn_work()}
 pub fn normal_step_progress(&self)->RetainedCloneProgress{self.writer.normal_step_progress()}
 /// 🪢️ Binds the writer step to its original physical sources.
 pub fn bind_original_turn(&mut self,settlement:&semio_framework_value::native_encoding::NativeEncodeEffectSettlement,extra:RetainedCloneProgress)->Result<(),ValueError>{self.writer.bind_original_turn(settlement,extra)}
 /// 🧾️ Settles only the exact original writer receipt.
 pub fn acknowledge_posted_turn(&mut self,receipt:semio_framework_value::native_encoding::NativeEncodeEffectReceipt)->Result<(),(ValueError,semio_framework_value::native_encoding::NativeEncodeEffectReceipt)>{self.writer.acknowledge_posted_turn(receipt)}
 /// 🧱️ Preserves the original allocation witnesses until the caller settles them.
 pub fn allocation_state_mut(&mut self)->(&mut Option<usize>,&mut Option<semio_framework_value::native_encoding::NativeEncodeAllocationProgress>,&mut Option<semio_framework_value::native_encoding::NativeEncodeAllocationOutcome>){self.writer.allocation_state_mut()}
 pub fn cancel(&mut self){self.cancelled=true}
}
impl RetireOwned for ViewerImageJson{
 type RetirementCursor=<(DslValue,PreparedRasterUri,JsonBorrowedWriteCursor) as RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{self.writer.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{(self.record,self.uri.uri,self.writer).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
