//! 🧪️ Lightweight independent host shim for the actual component-preview cursor.
extern crate self as ui_scene;
extern crate self as semio_framework_value;
extern crate self as semio_os_infinite_world_bridge;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize, pub released_bytes:usize }
pub mod math {
    #[derive(Debug)] pub enum Mesh3dFault { Schema, Stale, Order, ItemCapacity, ByteCapacity }
    pub enum Mesh3dField { Positions, Normals, VertexIds, Indices }
    #[derive(Clone,Copy)] pub struct Mesh3dLease;
    pub struct Schema { pub vertex_ids:u32, pub vertices:u32, pub indices:u32 }
    pub struct SourceVertex {pub source_id:u32,pub position:[f32;3],pub normal:[f32;3]}
    #[derive(Clone,Copy)] pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
    impl Vec3 {pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}}
    #[derive(Clone,Copy)] pub struct Mat4;
    impl Mat4 {pub fn identity()->Self{Self} pub fn inverse(self)->Self{self} pub fn transform_point(self,p:Vec3)->Vec3{p}}
    impl Mesh3dLease {
        pub fn schema(self)->Result<Schema,Mesh3dFault>{Ok(Schema{vertex_ids:195,vertices:195,indices:195})}
        pub fn aabb(self)->Result<([f32;3],[f32;3]),Mesh3dFault>{Ok(([0.0;3],[195.0;3]))}
        pub fn vertex_with_source(self,item:u32)->Result<SourceVertex,Mesh3dFault>{Ok(SourceVertex{source_id:item%5,position:[item as f32,0.0,0.0],normal:[0.0,0.0,1.0]})}
        pub fn triangle_indices(self,item:u32)->Result<[u32;3],Mesh3dFault>{Ok([item*3,item*3+1,item*3+2])}
        pub fn u32(self,field:Mesh3dField,index:u32)->Result<u32,Mesh3dFault>{Ok(match field { Mesh3dField::Indices=>index, _=>index % 5 })}
        pub fn vec3(self,_:Mesh3dField,index:u32)->Result<[f32;3],Mesh3dFault>{Ok([index as f32,0.0,0.0])}
    }
}
#[derive(Clone,Copy)] pub struct WorldComponentPreviewMotion<'a>{pub marker:std::marker::PhantomData<&'a ()>}
impl WorldComponentPreviewMotion<'_>{pub fn point(self,_:u32,p:math::Vec3)->math::Vec3{p}}
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🦀️.rs"] mod component_preview;
#[test] fn pages_keep_sorted_render_slots_and_retire_incrementally(){
    use component_preview::WorldComponentPreviewSelection;
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:1};
    let mut cursor=WorldComponentPreviewSelection::new(math::Mesh3dLease,42).unwrap();
    assert!(cursor.selected().is_none());
    assert!(!cursor.ready());
    assert_eq!(cursor.progress(),(0,195));
    assert!(cursor.step(&[1,2,3,4],43,grant).is_err());
    for _ in 0..400 { if cursor.step(&[1,2,3,4],42,grant).unwrap().complete {break;} }
    assert!(cursor.ready());
    assert_eq!(cursor.progress(),(195,195));
    let slots=cursor.selected().unwrap().collect::<Vec<_>>();
    let expected=(0..195u32).filter(|n|n%5!=0).collect::<Vec<_>>();
    assert_eq!(slots.iter().map(|slot|slot.vertex).collect::<Vec<_>>(),expected);
    assert!(slots.iter().all(|slot|slot.source_vertex==slot.vertex%5&&slot.position==[slot.vertex as f32,0.0,0.0]));
    assert!(!cursor.close_step(RetainedCloneGrant::default()).complete);
    assert!(!cursor.close_step(grant).complete);
    assert!(!cursor.close_step(grant).complete);
    assert!(cursor.close_step(grant).complete);
}

#[test] fn selected_incident_triangles_are_ordered_and_retired(){
    use component_preview::WorldComponentPreviewTouchedFaces;
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:1};
    let mut cursor=WorldComponentPreviewTouchedFaces::new(math::Mesh3dLease,42).unwrap();
    assert!(cursor.faces().is_none());
    for _ in 0..100 { if cursor.step(&[1,2,3,4],42,grant).unwrap().complete {break;} }
    assert!(cursor.ready());assert_eq!(cursor.progress(),(65,65));
    let faces=cursor.faces().unwrap().collect::<Vec<_>>();
    assert_eq!(faces.len(),65);
    for (index,face) in faces.iter().enumerate(){assert_eq!(face.triangle,index as u32);assert_eq!(face.vertices,[3*index as u32,3*index as u32+1,3*index as u32+2]);}
    assert!(!cursor.close_step(grant).complete);assert!(cursor.close_step(grant).complete);
}
