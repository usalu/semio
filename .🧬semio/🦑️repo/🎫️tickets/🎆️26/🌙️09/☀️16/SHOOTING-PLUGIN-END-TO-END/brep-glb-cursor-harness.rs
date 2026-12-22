const EMPTY_SCENE_JSON: &[u8] = br#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{}]}"#;
pub struct MeshData { pub positions:Vec<f32>, pub normals:Vec<f32>, pub uvs:Vec<f32>, pub indices:Vec<u32> }
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs"]
mod stream;
use stream::{GlbSource,GlbCursor};
struct Source { mesh: MeshData, payload: Vec<u8> }
impl GlbSource for Source {
 fn read_work(&self)->u64 {1} fn valid_layout(&self)->bool { self.mesh.valid_layout() } fn vertices(&self)->usize { self.mesh.vertices() } fn indices(&self)->usize { self.mesh.indices() } fn has_normals(&self)->bool { self.mesh.has_normals() } fn has_uvs(&self)->bool { self.mesh.has_uvs() }
 fn position(&self,i:usize)->(Option<[f32;3]>,u64) {self.mesh.position(i)} fn normal(&self,i:usize)->(Option<[f32;3]>,u64) {self.mesh.normal(i)} fn uv(&self,i:usize)->(Option<[f32;2]>,u64) {self.mesh.uv(i)} fn index(&self,i:usize)->(Option<u32>,u64) {self.mesh.index(i)} fn attachment(&self)->Option<stream::GlbAttachment<'_>> {Some(stream::GlbAttachment {name:"SEMIO_brep",bytes:&self.payload})}
}
fn main(){ for uv in [false,true] {
 let source=Source {mesh:MeshData {positions:vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0],normals:vec![0.0,0.0,1.0,0.0,0.0,1.0,0.0,0.0,1.0],uvs:if uv {vec![0.0,0.0,1.0,0.0,0.0,1.0]} else {vec![]},indices:vec![0,1,2]},payload:include_bytes!("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🧪️tests/🧫️brep/🔣️.json").to_vec()};
 let mut cursor=GlbCursor::new(&source).unwrap();let mut bytes=Vec::new(); loop {let mut byte=[0];let demand=cursor.next_copy_demand();let work=cursor.next_work_demand(&source);let turn=cursor.advance(&source,&mut [],&mut byte,1,demand,1,work).unwrap();if turn.written>0{bytes.push(byte[0]);}if turn.complete{break}}
 std::fs::write(std::env::args().nth(1).unwrap()+if uv {"/brep-uv.glb"} else {"/brep.glb"},bytes).unwrap(); }}
