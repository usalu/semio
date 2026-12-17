extern crate semio_s_fem_mesh;
use semio_s_fem_mesh::{MeshBoundaryEdge,MeshBoundaryFinishCursor,MeshBoundaryGrant,MeshBoundaryPageFault,MeshBoundaryProgress};
fn main() {
    let grant=MeshBoundaryGrant{items:1,copy_bytes:1<<20,capacity_bytes:1<<20,release_bytes:1<<20,depth:8};
    let edges=[MeshBoundaryEdge{vertices:[0,1],ordinal:0},MeshBoundaryEdge{vertices:[1,4],ordinal:0},MeshBoundaryEdge{vertices:[4,2],ordinal:1},MeshBoundaryEdge{vertices:[2,0],ordinal:2}];
    let mut cursor=MeshBoundaryFinishCursor::admit(7,grant).unwrap().unwrap().0;
    assert_eq!(cursor.count_step(8,true,grant),Err(MeshBoundaryPageFault::Order));
    for _ in edges {cursor.count_step(7,true,grant).unwrap();} cursor.count_step(7,false,grant).unwrap();
    assert_eq!(cursor.count(),Some(edges.len()));cursor.admit_pages(grant).unwrap();
    while !cursor.reserve_step(grant).unwrap().0 {}
    for (index,edge) in edges.iter().enumerate(){assert_eq!(cursor.write_step(7,index,*edge,MeshBoundaryGrant{copy_bytes:0,..grant}).unwrap(),MeshBoundaryProgress::default());cursor.write_step(7,index,*edge,grant).unwrap();}
    cursor.seal(grant).unwrap();let(mut pages,_)=cursor.take_ready(grant).unwrap();
    for (index,edge) in edges.iter().enumerate(){assert_eq!(pages.get(index),Some(*edge));}
    while !pages.close_step(grant).0 {} assert!(pages.terminal_is_empty());assert!(cursor.terminal_is_empty());
    let domain=semio_s_fem_mesh::PlanarDomain{outer:vec![[0.,0.],[0.,4.],[4.,4.],[4.,0.]],holes:vec![vec![[1.,1.],[3.,1.],[3.,3.],[1.,3.]]]};
    let controls=semio_s_fem_mesh::MeshControls{size:0.6,..Default::default()};
    let ordinary=semio_s_fem_mesh::mesh_domain(&domain,&controls).unwrap();
    let region=semio_s_fem_mesh::MeshRegion{domain,controls};
    let mut cancelled=semio_s_fem_mesh::MeshBuild::conforming_with_boundary_origins(&[region.clone()]).unwrap();
    cancelled.step(1).unwrap();
    assert_eq!(cancelled.abandon_boundary_origins_step(MeshBoundaryGrant{copy_bytes:0,..grant}).unwrap(),(false,MeshBoundaryProgress::default()));
    assert_eq!(cancelled.abandon_boundary_origins_step(grant).unwrap().1.items,1);
    assert!(cancelled.step(1).is_err());
    let mut releases=0;loop{let(done,turn)=cancelled.abandon_boundary_origins_step(grant).unwrap();releases+=turn.items;if done{break}assert_eq!(turn.items,1)}assert!(releases>1);
    let mut single=semio_s_fem_mesh::MeshBuild::conforming_with_boundary_origins(&[region.clone()]).unwrap();
    let mut finish_turns=0;
    while single.step(1).unwrap().stage!=semio_s_fem_mesh::MeshBuildStage::Done {if single.stage()==semio_s_fem_mesh::MeshBuildStage::Finish{finish_turns+=1;assert!(single.take_outcome().is_none());}}
    assert!(finish_turns>10);
    let first=single.boundary_origins_close_demand().expect("retained origins");
    assert_eq!(single.close_boundary_origins_step(MeshBoundaryGrant{copy_bytes:0,..grant}).unwrap(),(false,MeshBoundaryProgress::default()));
    assert_eq!(single.boundary_origins_close_demand(),Some(first));
    let mut retired=0;loop{let(done,turn)=single.close_boundary_origins_step(grant).unwrap();retired+=turn.items;if done{break}assert_eq!(turn.items,1);}assert!(retired>1);
    let single_outcome=single.take_outcome().unwrap();
    let mut build=semio_s_fem_mesh::MeshBuild::conforming_with_boundary_origins(&[region]).unwrap();
    while build.step(128).unwrap().stage!=semio_s_fem_mesh::MeshBuildStage::Done {}
    let outcome=build.take_outcome().unwrap();assert_eq!(single_outcome,outcome);assert_eq!(ordinary.mesh,outcome.mesh);let mut counts=[0usize;8];
    for edge in &outcome.boundary_edges {counts[edge.ordinal as usize]+=1;}
    assert!(counts.into_iter().all(|count|count>1));
    println!("funded boundary count, write, close, and common provenance passed");
}



