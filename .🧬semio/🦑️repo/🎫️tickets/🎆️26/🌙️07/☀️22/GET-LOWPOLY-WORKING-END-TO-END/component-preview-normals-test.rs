//! 🧪️ Lightweight host shim for the actual retained normal-patch source.
extern crate self as ui_scene;
extern crate self as semio_framework_value;
extern crate self as semio_os_infinite_world_bridge;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize, pub released_bytes:usize }
const FIXTURE:&str=include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/📐️normal-patches/🔣️.json");
fn numbers(name:&str)->Vec<f32>{let v=FIXTURE.split(&format!("\"{}\"",name)).nth(1).unwrap().split('[').nth(1).unwrap().split(']').next().unwrap();v.split(',').filter_map(|s|s.trim().parse().ok()).collect()}
pub mod math {
    #[derive(Debug)] pub enum Mesh3dFault { Schema, Stale, Order, ItemCapacity, ByteCapacity }
    pub enum Mesh3dField { Positions, Normals, VertexIds, Indices }
    #[derive(Clone,Copy)] pub struct Mesh3dLease {pub large:bool}
    pub struct Schema { pub vertex_ids:u32, pub vertices:u32, pub indices:u32 }
    pub struct SourceVertex {pub source_id:u32,pub position:[f32;3],pub normal:[f32;3]}
    #[derive(Clone,Copy)] pub struct Vec3 { pub x:f32,pub y:f32,pub z:f32 }
    impl Vec3 {pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}}
    #[derive(Clone,Copy)] pub struct Mat4 { pub inverse:bool, pub identity:bool }
    impl Mat4 {
        pub fn identity()->Self{Self{inverse:false,identity:true}}
        pub fn inverse(self)->Self{Self{inverse:!self.inverse,identity:self.identity}}
        pub fn transform_point(self,p:Vec3)->Vec3 {if self.identity {p} else if self.inverse {Vec3::new(-p.y/2.0,-p.x/3.0,p.z)} else {Vec3::new(-3.0*p.y,-2.0*p.x,p.z)}}
    }
    impl Mesh3dLease {
        pub fn schema(self)->Result<Schema,Mesh3dFault>{let n=if self.large{4200}else{6};Ok(Schema{vertex_ids:n,vertices:n,indices:n})}
        pub fn vertex_with_source(self,item:u32)->Result<SourceVertex,Mesh3dFault>{let position=if self.large{[(item%64)as f32,(item/64)as f32,0.0]}else{self.vec3(Mesh3dField::Positions,item)?};Ok(SourceVertex{source_id:item,position,normal:[0.0,0.0,1.0]})}
        pub fn triangle_indices(self,item:u32)->Result<[u32;3],Mesh3dFault>{if self.large {Ok([item*3,item*3+1,item*3+2])}else{Ok([self.u32(Mesh3dField::Indices,3*item)?,self.u32(Mesh3dField::Indices,3*item+1)?,self.u32(Mesh3dField::Indices,3*item+2)?])}}
        pub fn aabb(self)->Result<([f32;3],[f32;3]),Mesh3dFault>{Ok(([0.0,0.0,0.0],[5.0,5.0,5.0]))}
        pub fn u32(self,field:Mesh3dField,index:u32)->Result<u32,Mesh3dFault>{Ok(match field {Mesh3dField::Indices=>super::numbers("indices")[index as usize] as u32,_=>index})}
        pub fn vec3(self,field:Mesh3dField,index:u32)->Result<[f32;3],Mesh3dFault>{let v=if matches!(field,Mesh3dField::Positions){super::numbers("positions")}else{vec![0.0,0.0,1.0].repeat(6)};let i=index as usize*3;Ok([v[i],v[i+1],v[i+2]])}
    }
}
#[derive(Clone,Copy)] pub struct WorldComponentPreviewMotion<'a>{pub translation:[f32;3],pub mode:u8,pub marker:std::marker::PhantomData<&'a ()>}
impl WorldComponentPreviewMotion<'_>{pub fn point(self,id:u32,p:math::Vec3)->math::Vec3{if id!=0{return p} match self.mode { 1=>math::Vec3::new(1.0-(p.y-2.0),2.0+(p.x-1.0),p.z), 2=>math::Vec3::new(1.0+2.0*(p.x-1.0),2.0+0.5*(p.y-2.0),p.z), _=>math::Vec3::new(p.x+self.translation[0],p.y+self.translation[1],p.z+self.translation[2]) }}}
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/📐️normal-patches/🦀️.rs"] mod normal_patches;
fn approx(a:f32,b:f32){assert!((a-b).abs()<0.00001,"{a} != {b}");}
#[test] fn sparse_patches_include_unmoved_neighbor_contributions_and_bounds(){
    use normal_patches::WorldComponentPreviewMesh;
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:1};
    let mut mesh=WorldComponentPreviewMesh::new(math::Mesh3dLease{large:false},42).unwrap();
    for _ in 0..100 {let step=mesh.prepare_step(&[0],42,grant).unwrap();assert!(step.progress.retained_capacity_bytes<=grant.maximum_capacity_bytes);if step.complete {break;}}
    assert!(mesh.ready());let model=math::Mat4{inverse:false,identity:false};mesh.begin_sample(1,model).unwrap();
    let motion=WorldComponentPreviewMotion{translation:[1.0,2.0,0.0],mode:0,marker:std::marker::PhantomData};
    for _ in 0..100 {if mesh.sample_step(motion,1,grant).unwrap().complete {break;}}
    let expected_vertices=numbers("expectedVertices");let positions=numbers("expectedPositions");let normals=numbers("expectedNormals");assert_eq!(mesh.patch_count(),Some(expected_vertices.len()));
    for i in 0..expected_vertices.len(){let p=mesh.patch(i).unwrap();assert_eq!(p.vertex,expected_vertices[i] as u32);for j in 0..3{approx(p.position[j],positions[i*3+j]);approx(p.normal[j],normals[i*3+j]);}}
    let (a,b)=mesh.bounds().unwrap();let bounds=numbers("expectedBounds");for j in 0..3{approx(a[j],bounds[j]);approx(b[j],bounds[j+3]);}
    for (sample,mode,prefix) in [(2,1,"rotation"),(3,2,"scale")] {
        mesh.begin_sample(sample,model).unwrap();let next=WorldComponentPreviewMotion{translation:[0.0;3],mode,marker:std::marker::PhantomData};
        for _ in 0..100 {if mesh.sample_step(next,sample,grant).unwrap().complete {break;}}
        let expected_position=numbers(&format!("{}Positions",prefix));let expected_normal=numbers(&format!("{}Normals",prefix));
        for i in 0..expected_vertices.len(){let p=mesh.patch(i).unwrap();for j in 0..3{approx(p.position[j],expected_position[i*3+j]);approx(p.normal[j],expected_normal[i*3+j]);}}
    }
    mesh.begin_sample(4,model).unwrap();mesh.sample_step(motion,4,grant).unwrap();mesh.begin_sample(5,model).unwrap();assert!(mesh.sample_step(motion,4,grant).is_err());
    for _ in 0..100 {if mesh.close_step(grant).complete{return;}}panic!("retirement did not finish");
}

#[test] fn large_mesh_capture_batches_retained_items_under_one_item_turns(){
    use normal_patches::WorldComponentPreviewMesh;
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:1};
    let mut mesh=WorldComponentPreviewMesh::new(math::Mesh3dLease{large:true},77).unwrap();
    let mut items=0usize;let mut total_work=0u64;let mut last=0u64;
    for _ in 0..1000 {
        let step=mesh.prepare_step(&[0],77,grant).unwrap();
        assert!(step.progress.copied_items<=1);assert!(step.progress.copied_bytes<=4096);assert!(step.progress.retained_capacity_bytes<=4096);assert!(step.work<=64);
        items+=step.progress.copied_items;total_work+=step.work;
        let (done,total)=mesh.preparation_progress();assert!(done>=last);assert!(done<=total);last=done;
        if step.complete {break;}
    }
    assert!(mesh.ready());assert_eq!(total_work,11200);assert!(items<256,"{items} retained items for 4200 vertices");
    mesh.begin_sample(1,math::Mat4::identity()).unwrap();let motion=WorldComponentPreviewMotion{translation:[1.0,0.0,0.0],mode:0,marker:std::marker::PhantomData};
    for _ in 0..100 {if mesh.sample_step(motion,1,grant).unwrap().complete{break;}}
    assert_eq!(mesh.patch_count(),Some(3));assert_eq!(mesh.patch(0).unwrap().vertex,0);assert_eq!(mesh.patch(2).unwrap().vertex,2);
    for _ in 0..256 {if mesh.close_step(grant).complete{return;}}panic!("large owner did not retire");
}
