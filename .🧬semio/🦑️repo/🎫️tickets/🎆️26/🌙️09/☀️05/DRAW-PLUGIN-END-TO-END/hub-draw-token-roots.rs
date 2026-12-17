//! 🗺️ Projects compact Draw roots from authenticated record tokens without owning pixels.
use semio_framework_pack_record_retained::{RetainedValueToken as Token,RetainedValueRole as Role,RetainedValueContainer as Container};
use semio_s_artifact_draw_drawing_model::raster_blob::{BlobReference,RasterReference};
const ROOT:u8=1;const ASSETS:u8=2;const ASSET:u8=3;const RASTER:u8=4;const BLOB:u8=5;const OTHER:u8=0;
#[derive(Default)]struct Asset{width:Option<u64>,height:Option<u64>,samples:Option<u64>,rw:Option<u64>,rh:Option<u64>,format:Option<u64>,version:Option<u64>,root:Option<[u8;32]>,size:Option<u64>,pages:Option<u64>,blob:bool}
pub struct DrawRootTokens{depth:usize,contexts:[u8;128],fields:[u16;128],seen:[u16;128],asset:Asset,started:bool,ended:bool,complete:bool}
impl Default for DrawRootTokens{fn default()->Self{Self{depth:0,contexts:[0;128],fields:[u16::MAX;128],seen:[0;128],asset:Asset::default(),started:false,ended:false,complete:false}}}
impl DrawRootTokens{
 /// 📥️ Observes one verified token. Roots remain provisional until Complete and schema identity are checked.
 pub fn push(&mut self,token:Token,mut symbol:impl FnMut(u64)->Option<[u8;32]>)->Result<Option<BlobReference>,&'static str>{
  if self.complete{return Err("tokens after complete")}
  match token{
   Token::Begin{kind,count}=>{
    if self.depth>=self.contexts.len(){return Err("record depth")}
    let (parent,field)=if self.depth==0{(OTHER,u16::MAX)}else{(self.contexts[self.depth-1],self.fields[self.depth-1])};
    let ctx=match (parent,field,kind){(_,_,Container::Record)if self.depth==0&&!self.started=>{self.started=true;ROOT},(ROOT,4,Container::Map)=>ASSETS,(ASSETS,_,Container::Record)=>{self.asset=Asset::default();ASSET},(ASSET,3,Container::Record)=>{self.asset.blob=true;RASTER},(RASTER,3,Container::Record)=>BLOB,_=>OTHER};
    if parent==ASSET&&field==2&&matches!(kind,Container::List|Container::PackedF64|Container::PackedVarint){self.asset.samples=Some(count)}
    self.contexts[self.depth]=ctx;self.fields[self.depth]=u16::MAX;self.seen[self.depth]=0;self.depth+=1;
   }
   Token::End(kind)=>{if self.depth==0{return Err("unexpected end")}let ctx=self.contexts[self.depth-1];self.depth-=1;
    if ctx==ROOT{if kind!=Container::Record{return Err("root framing")}self.ended=true}
    if ctx==ASSET {if kind!=Container::Record{return Err("asset framing")}if self.asset.blob{let a=&self.asset;let width=u32::try_from(a.width.ok_or("asset width")?).map_err(|_|"asset width")?;let height=u32::try_from(a.height.ok_or("asset height")?).map_err(|_|"asset height")?;if a.rw!=Some(width as u64)||a.rh!=Some(height as u64)||a.format!=Some(0)||a.samples.unwrap_or(0)!=0{return Err("raster storage")};let root=BlobReference{version:u8::try_from(a.version.ok_or("version")?).map_err(|_|"version")?,root:a.root.ok_or("root")?,size:a.size.ok_or("size")?,pages:u32::try_from(a.pages.ok_or("pages")?).map_err(|_|"pages")?};RasterReference{width,height,blob:root}.validate().map_err(|_|"raster extent")?;return Ok(Some(root))}}
   }
   Token::Unsigned{role:Role::FieldId,value}=>{if self.depth==0||value>u16::MAX as u64{return Err("field id")}let i=self.depth-1;let field=value as u16;if self.contexts[i]!=OTHER&&field<16{let bit=1u16<<field;if self.seen[i]&bit!=0{return Err("duplicate field")}self.seen[i]|=bit}self.fields[i]=field;}
   Token::Unsigned{role,value}=>{if self.depth==0{return Err("scalar outside record")}let i=self.depth-1;match(self.contexts[i],self.fields[i],role){(ASSET,0,Role::Unsigned)=>self.asset.width=Some(value),(ASSET,1,Role::Unsigned)=>self.asset.height=Some(value),(RASTER,0,Role::Unsigned)=>self.asset.rw=Some(value),(RASTER,1,Role::Unsigned)=>self.asset.rh=Some(value),(RASTER,2,Role::Enum)=>self.asset.format=Some(value),(BLOB,0,Role::Unsigned)=>self.asset.version=Some(value),(BLOB,1,Role::Symbol)=>self.asset.root=Some(symbol(value).ok_or("root symbol")?),(BLOB,2,Role::Unsigned)=>self.asset.size=Some(value),(BLOB,3,Role::Unsigned)=>self.asset.pages=Some(value),_=>{}}}
   Token::Tag{value,..}=>{if self.depth==0{return Err("tag outside root")}let i=self.depth-1;let ctx=self.contexts[i];let field=self.fields[i];let valid=match(ctx,field){(ROOT,4)=>value==0x10,(ASSET,0|1)=>value==0x04,(ASSET,2)=>matches!(value,0x0c|0x15|0x16),(ASSET,3)=>matches!(value,0x00|0x0e|0x0d),(RASTER,0|1)=>value==0x04,(RASTER,2)=>value==0x0a,(RASTER,3)=>matches!(value,0x0e|0x0d),(BLOB,0|2|3)=>value==0x04,(BLOB,1)=>value==0x06,_=>true};if !valid{return Err("unexpected field tag")}if ctx==ASSET&&field==3&&value==0x0e{self.asset.blob=true}}
   Token::Complete{..}=>{if self.depth!=0||!self.started||!self.ended{return Err("incomplete containers")}self.complete=true}
   _=>{}
  }Ok(None)
 }
 pub fn is_complete(&self)->bool{self.complete}
}
