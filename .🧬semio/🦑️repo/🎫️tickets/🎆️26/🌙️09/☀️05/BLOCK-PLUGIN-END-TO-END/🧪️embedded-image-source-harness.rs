extern crate self as store;
extern crate self as semio_framework_value;
extern crate self as semio_framework_artifact_reference;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_semio_base;
extern crate self as semio_s_artifact_stdio_semio_mesh;
extern crate self as semio_s_artifact_stdio_gltf_model;
#[derive(Debug)] pub struct PackError;
impl From<ValueError> for PackError {fn from(_:ValueError)->Self{Self}}
pub struct ValueError; pub enum ValueRefusalKind{InvalidValue}
impl ValueError{pub fn new<T:Into<String>>(_:ValueRefusalKind,_:T)->Self{Self}}
#[derive(Clone,Copy)]pub struct Dialect{pub artifact_kind:&'static str,pub standard:StandardId,pub subset:SubsetId}
#[derive(Clone,Copy)]pub struct StandardId(pub &'static str);
#[derive(Clone,Copy)]pub struct SubsetId(pub &'static str);impl SubsetId{pub const ANY:Self=Self("*");}
pub enum IoFidelity{Lossy}
pub struct Noticed<T>(T);impl<T> Noticed<T>{pub fn plain(t:T)->Self{Self(t)}}
pub fn dropped<T>(v:Noticed<T>,_:&str,_:usize,_:&str,_:&str)->Noticed<T>{v}
pub trait ArtifactSerializer{type From;type Into;const FROM:Dialect;const INTO:Dialect;const FIDELITY:IoFidelity;async fn serialize_noticed(from:&Self::From)->Result<Noticed<Self::Into>,PackError>;async fn serialize(from:&Self::From)->Result<Self::Into,PackError>;}
pub mod schema {pub mod snapshot {
 #[derive(Clone,Copy,Debug)]pub enum SemioTopology{Points,Lines,LineStrip,Triangles,TriangleStrip,TriangleFan}
 pub struct Point{pub x:f64,pub y:f64,pub z:f64} pub struct Uv{pub u:f64,pub v:f64} pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
 pub struct Primitive{pub id:String,pub topology:SemioTopology,pub positions:Vec<Point>,pub normals:Vec<Point>,pub uvs:Vec<Uv>,pub colors:Vec<Color>,pub indices:Vec<u32>,pub material_id:Option<String>}
 pub struct Mesh{pub id:String,pub primitives:Vec<Primitive>}
 pub struct Material{pub id:String,pub base_color:Color,pub metallic:f32,pub roughness:f32,pub base_color_texture:Option<String>,pub metallic_roughness_texture:Option<String>,pub normal_texture:Option<String>,pub occlusion_texture:Option<String>,pub emissive_texture:Option<String>}
 pub struct Texture{pub id:String,pub mime:String,pub bytes:Vec<u8>}
 pub struct SemioMeshSnapshot{pub meshes:Vec<Mesh>,pub materials:Vec<Material>,pub textures:Vec<Texture>}
}}
pub mod standards {pub mod v2_0 {pub mod subsets {pub mod any {
 pub mod io {pub fn encode_data_uri(_: &str,_:&[u8])->String{panic!("embedded path encoded data uri")}}
 pub mod schema {
  pub const STDIO_GLTF_DOCUMENT_SCHEMA:&str="test";
  pub mod snapshot {
   #[derive(Debug,Clone,Copy)]pub enum GltfComponentType{Float,UnsignedInt,Other}
   pub enum GltfAccessorType{Vec2,Vec3,Vec4,Scalar}
   pub struct GltfAccessor{pub buffer_view:Option<usize>,pub byte_offset:usize,pub component_type:GltfComponentType,pub normalized:bool,pub count:usize,pub kind:GltfAccessorType,pub max:Option<Vec<f64>>,pub min:Option<Vec<f64>>,pub sparse:Option<()>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfBuffer{pub byte_length:usize,pub uri:Option<String>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfBufferView{pub buffer:usize,pub byte_offset:usize,pub byte_length:usize,pub byte_stride:Option<usize>,pub target:Option<u64>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   pub enum GltfAlphaMode{Opaque}
   pub struct GltfTextureInfo{pub index:usize,pub tex_coord:usize,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfNormalTextureInfo{pub index:usize,pub tex_coord:usize,pub scale:f64,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfOcclusionTextureInfo{pub index:usize,pub tex_coord:usize,pub strength:f64,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfPbrMetallicRoughness{pub base_color_factor:[f64;4],pub base_color_texture:Option<GltfTextureInfo>,pub metallic_factor:f64,pub roughness_factor:f64,pub metallic_roughness_texture:Option<GltfTextureInfo>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfMaterial{pub name:Option<String>,pub pbr_metallic_roughness:Option<GltfPbrMetallicRoughness>,pub normal_texture:Option<GltfNormalTextureInfo>,pub occlusion_texture:Option<GltfOcclusionTextureInfo>,pub emissive_texture:Option<GltfTextureInfo>,pub emissive_factor:[f64;3],pub alpha_mode:GltfAlphaMode,pub alpha_cutoff:f64,pub double_sided:bool,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfImage{pub uri:Option<String>,pub mime_type:Option<String>,pub buffer_view:Option<usize>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfTexture{pub sampler:Option<usize>,pub source:Option<usize>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfPrimitive{pub attributes:Vec<(String,usize)>,pub indices:Option<usize>,pub material:Option<usize>,pub mode:Option<u64>,pub targets:Vec<()>,pub extensions:Option<()>,pub extras:Option<()>}
   pub struct GltfMesh{pub primitives:Vec<GltfPrimitive>,pub weights:Vec<f64>,pub name:Option<String>,pub extensions:Option<()>,pub extras:Option<()>}
   #[derive(Default)]pub struct GltfNode{pub mesh:Option<usize>,pub name:Option<String>}
   #[derive(Default)]pub struct GltfScene{pub nodes:Vec<usize>}
   #[derive(Default)]pub struct GltfDocument{pub meshes:Vec<GltfMesh>,pub materials:Vec<GltfMaterial>,pub images:Vec<GltfImage>,pub textures:Vec<GltfTexture>,pub accessors:Vec<GltfAccessor>,pub buffer_views:Vec<GltfBufferView>,pub nodes:Vec<GltfNode>,pub scenes:Vec<GltfScene>,pub scene:Option<usize>,pub buffers:Vec<GltfBuffer>}
   pub enum GltfSourceForm{Json}
   pub struct GltfSnapshot{pub schema:String,pub document:GltfDocument,pub buffers:Vec<Vec<u8>>,pub source_form:GltfSourceForm,pub omitted_opaque_glb_chunks:bool}
  }
 }
}}}}
#[path="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎬️gltf/🔖️2.0/✳️any/🦀️.rs"] mod serializer;
fn main(){use schema::snapshot::*;let m=SemioMeshSnapshot{meshes:vec![Mesh{id:"m".into(),primitives:vec![Primitive{id:"p".into(),topology:SemioTopology::Triangles,positions:vec![Point{x:0.,y:0.,z:0.},Point{x:1.,y:0.,z:0.},Point{x:0.,y:1.,z:0.}],normals:vec![],uvs:vec![],colors:vec![],indices:vec![],material_id:None}]}],materials:vec![],textures:vec![Texture{id:"t".into(),mime:"image/png".into(),bytes:vec![1,2,3]},Texture{id:"u".into(),mime:"image/jpeg".into(),bytes:vec![4,5]}]};let s=serializer::SemioMeshToGltf::serialize_with_embedded_images(&m,1000).unwrap();for(i,img)in s.document.images.iter().enumerate(){assert!(img.uri.is_none());let v=&s.document.buffer_views[img.buffer_view.unwrap()];assert_eq!(v.byte_offset%4,0);assert_eq!(&s.buffers[0][v.byte_offset..v.byte_offset+v.byte_length],m.textures[i].bytes);}assert!(serializer::SemioMeshToGltf::serialize_with_embedded_images(&m,s.buffers[0].len()-1).is_err());println!("actual serializer embedded-image branch preserved two aligned byte images and refused undersized budget; shape stubs");}
