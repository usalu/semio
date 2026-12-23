//! 🕸️ Complete managed halfedge state is distinct from independent source text and child identity.
use semio_framework_value::DslValue;
use semio_framework_dsl_record_derive::DslRecord;
use semio_framework_value_derive::{ToValue,FromValue};
use semio_framework_3d::mesh::{MeshAttributeDomain,MeshAttributeSemantic,MeshAttributeInterpolation};
pub use semio_framework_3d::mesh::{MeshAttributeDomain as LowpolyMeshAttributeDomain,MeshAttributeSemantic as LowpolyMeshAttributeSemantic,MeshAttributeInterpolation as LowpolyMeshAttributeInterpolation};

#[derive(Clone,Debug,PartialEq,DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyMeshState {
    pub vertices:Vec<LowpolyMeshVertex>,
    pub halfedges:Vec<LowpolyMeshHalfedge>,
    pub faces:Vec<LowpolyMeshFace>,
    pub uv_seams:Vec<u32>,
    pub attributes:Vec<LowpolyMeshAttribute>,
    pub materials:Vec<LowpolyMeshMaterial>,
    pub textures:Vec<LowpolyMeshTexture>,
}
#[derive(Clone,Debug,DslRecord,ToValue,FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LowpolyMeshVertex {#[canonical_json(hex_word)] pub position:[f32;3],#[canonical_json(hex_word)] pub normal:Option<[f32;3]>,pub halfedge:Option<u32>}
#[derive(Clone,Debug,DslRecord,ToValue,FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LowpolyMeshHalfedge {pub vertex:u32,pub twin:Option<u32>,pub next:u32,pub face:Option<u32>,#[canonical_json(hex_word)] pub uv:[f32;2]}
#[derive(Clone,Debug,PartialEq,DslRecord,ToValue,FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LowpolyMeshFace {pub halfedge:u32,pub smooth:bool,pub flipped:bool}
#[derive(Clone,Debug,DslRecord,ToValue,FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub struct LowpolyMeshAttribute {
    pub name:String,
    pub domain:MeshAttributeDomain,
    pub semantic:MeshAttributeSemantic,
    pub interpolation:MeshAttributeInterpolation,
    pub values:Vec<DslValue>,
    pub indices:Option<Vec<u32>>,
}
#[derive(Clone,Debug,DslRecord,ToValue,FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub struct LowpolyMeshMaterial {pub name:String,pub value:DslValue}
#[derive(Clone,Debug,PartialEq,DslRecord,ToValue,FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LowpolyMeshTexture {pub name:String,pub mime:String,pub bytes:Vec<u8>}

impl LowpolyMeshState {
    /// 🕸️ A present empty owner differs from an absent mesh state.
    pub fn empty()->Self{Self{vertices:Vec::new(),halfedges:Vec::new(),faces:Vec::new(),uv_seams:Vec::new(),attributes:Vec::new(),materials:Vec::new(),textures:Vec::new()}}
    /// 🥽️ Own every kernel field directly without serializing a managed mesh document.
    pub fn from_mesh(mesh:semio_framework_3d::mesh::HalfedgeMesh)->Self {
        let (vertices,halfedges,faces,seams,attributes,materials,textures)=mesh.into_owned_parts();
        let mut uv_seams:Vec<u32>=seams.into_iter().collect();uv_seams.sort_unstable();
        Self {
            vertices:vertices.into_iter().map(|vertex|LowpolyMeshVertex{position:vertex.position,normal:vertex.normal,halfedge:vertex.halfedge}).collect(),
            halfedges:halfedges.into_iter().map(|edge|LowpolyMeshHalfedge{vertex:edge.vertex,twin:edge.twin,next:edge.next,face:edge.face,uv:edge.uv}).collect(),
            faces:faces.into_iter().map(|face|LowpolyMeshFace{halfedge:face.halfedge,smooth:face.smooth,flipped:face.flipped}).collect(),
            uv_seams,
            attributes:attributes.into_iter().map(|(name,attribute)|LowpolyMeshAttribute{name,domain:attribute.domain,semantic:attribute.semantic,interpolation:attribute.interpolation,values:attribute.values,indices:attribute.indices}).collect(),
            materials:materials.into_iter().map(|(name,value)|LowpolyMeshMaterial{name,value}).collect(),
            textures:textures.into_iter().map(|(name,texture)|LowpolyMeshTexture{name,mime:texture.mime,bytes:texture.bytes}).collect(),
        }
    }
    /// 🩺️ Refuses a topology the kernel cannot walk: an index outside its list, a face loop that never closes, or a
    /// coordinate that is not a finite number.
    pub fn check_topology(&self)->Result<(),semio_framework_value::ValueError>{
        use semio_framework_value::{ValueError,ValueRefusalKind};
        let refuse=|cause:&str,index:usize|Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("damaged mesh: {cause} at {index}")));
        let (vertices,halfedges,faces)=(self.vertices.len(),self.halfedges.len(),self.faces.len());
        let within=|index:u32,length:usize|(index as usize)<length;
        for (index,vertex) in self.vertices.iter().enumerate(){
            if !vertex.position.iter().all(|value|value.is_finite()){return refuse("vertex position is not finite",index)}
            if vertex.halfedge.is_some_and(|edge|!within(edge,halfedges)){return refuse("vertex half-edge is out of range",index)}
        }
        for (index,edge) in self.halfedges.iter().enumerate(){
            if !within(edge.vertex,vertices)||!within(edge.next,halfedges)||edge.twin.is_some_and(|twin|!within(twin,halfedges))||edge.face.is_some_and(|face|!within(face,faces)){return refuse("half-edge reference is out of range",index)}
            if !edge.uv.iter().all(|value|value.is_finite()){return refuse("half-edge UV is not finite",index)}
        }
        let mut walked=vec![false;halfedges];
        for (index,face) in self.faces.iter().enumerate(){
            if !within(face.halfedge,halfedges){return refuse("face half-edge is out of range",index)}
            let mut edge=face.halfedge as usize;
            loop{
                if std::mem::replace(&mut walked[edge],true){return refuse("face loop does not close",index)}
                edge=self.halfedges[edge].next as usize;
                if edge==face.halfedge as usize{break}
            }
        }
        if let Some(seam)=self.uv_seams.iter().find(|seam|!within(**seam,halfedges)){return refuse("seam is out of range",*seam as usize)}
        Ok(())
    }
    /// 🧊️ Editable topology stays literal while unique named owners enter the real kernel.
    pub fn into_mesh(self)->Result<semio_framework_3d::mesh::HalfedgeMesh,semio_framework_value::ValueError>{
        use semio_framework_3d::mesh::{HalfedgeMesh,MeshVertex,HalfEdge,MeshFace,MeshAttribute,MeshTexture};
        use semio_framework_value::{ValueError,ValueRefusalKind};
        let guard=semio_framework_value::DecodedValue::new(self,<Self as semio_framework_dsl_record::DslField>::retire_decoded);
        let state=guard.get();
        state.check_topology()?;
        let unique=|names:Vec<&str>|->bool{let mut seen=std::collections::BTreeSet::new();names.into_iter().all(|name|seen.insert(name))};
        if !unique(state.attributes.iter().map(|value|value.name.as_str()).collect())||!unique(state.materials.iter().map(|value|value.name.as_str()).collect())||!unique(state.textures.iter().map(|value|value.name.as_str()).collect()){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"duplicate mesh namespace name"))}
        let mut seams=semio_framework_3d::mesh::HistoryFoldSet::new();for value in &state.uv_seams{if !seams.insert(*value){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"duplicate mesh seam identity"))}}
        let state=guard.take();
        let attributes=state.attributes.into_iter().map(|value|(value.name,MeshAttribute{domain:value.domain,semantic:value.semantic,interpolation:value.interpolation,values:value.values,indices:value.indices})).collect();
        let materials=state.materials.into_iter().map(|value|(value.name,value.value)).collect();
        let textures=state.textures.into_iter().map(|value|(value.name,MeshTexture{mime:value.mime,bytes:value.bytes})).collect();
        Ok(HalfedgeMesh::from_owned_parts(
            state.vertices.into_iter().map(|vertex|MeshVertex{position:vertex.position,normal:vertex.normal,halfedge:vertex.halfedge}).collect(),
            state.halfedges.into_iter().map(|edge|HalfEdge{vertex:edge.vertex,twin:edge.twin,next:edge.next,face:edge.face,uv:edge.uv}).collect(),
            state.faces.into_iter().map(|face|MeshFace{halfedge:face.halfedge,smooth:face.smooth,flipped:face.flipped}).collect(),
            seams,attributes,materials,textures,
        ))
    }
}

fn intrinsic_words_equal(left:&DslValue,right:&DslValue)->bool{
 let mut pending=vec![(left,right)];while let Some((left,right))=pending.pop(){match(left,right){
  (DslValue::Null,DslValue::Null)=>{},(DslValue::Bool(a),DslValue::Bool(b))if a==b=>{},(DslValue::Number(semio_framework_value::Number::UInt(a)),DslValue::Number(semio_framework_value::Number::UInt(b)))if a==b=>{},(DslValue::Number(semio_framework_value::Number::Int(a)),DslValue::Number(semio_framework_value::Number::Int(b)))if a==b=>{},(DslValue::Number(semio_framework_value::Number::Float(a)),DslValue::Number(semio_framework_value::Number::Float(b)))if a.to_bits()==b.to_bits()=>{},(DslValue::String(a),DslValue::String(b))if a==b=>{},(DslValue::Bytes(a),DslValue::Bytes(b))if a==b=>{},
  (DslValue::Array(a),DslValue::Array(b))if a.len()==b.len()=>{pending.extend(a.iter().zip(b));},
  (DslValue::Object(a),DslValue::Object(b))if a.len()==b.len()=>{for((an,av),(bn,bv))in a.iter().zip(b){if an!=bn{return false}pending.push((av,bv));}},_=>return false,
 }}true
}
impl PartialEq for LowpolyMeshVertex{fn eq(&self,other:&Self)->bool{self.position.map(f32::to_bits)==other.position.map(f32::to_bits)&&self.normal.map(|value|value.map(f32::to_bits))==other.normal.map(|value|value.map(f32::to_bits))&&self.halfedge==other.halfedge}}
impl PartialEq for LowpolyMeshHalfedge{fn eq(&self,other:&Self)->bool{self.vertex==other.vertex&&self.twin==other.twin&&self.next==other.next&&self.face==other.face&&self.uv.map(f32::to_bits)==other.uv.map(f32::to_bits)}}
impl PartialEq for LowpolyMeshAttribute{fn eq(&self,other:&Self)->bool{self.name==other.name&&self.domain==other.domain&&self.semantic==other.semantic&&self.interpolation==other.interpolation&&self.indices==other.indices&&self.values.len()==other.values.len()&&self.values.iter().zip(&other.values).all(|(a,b)|intrinsic_words_equal(a,b))}}
impl PartialEq for LowpolyMeshMaterial{fn eq(&self,other:&Self)->bool{self.name==other.name&&intrinsic_words_equal(&self.value,&other.value)}}

#[path = "✂️delta/🦀️.rs"]
mod delta;
pub use delta::*;
#[path="🔣️json/🦀️.rs"]
pub mod json;
#[path = "🌳️canonical/🦀️.rs"]
mod canonical;
use semio_framework_value_schema::intrinsic_json;

impl semio_framework_value::ToValue for LowpolyMeshState{fn to_value(&self)->DslValue{json::state_value(self)}}
impl semio_framework_value::FromValue for LowpolyMeshState{fn from_value(value:DslValue)->Result<Self,semio_framework_value::ValueError>{json::from_value(value)?.ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"present managed mesh state requires seven fields"))}}
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
