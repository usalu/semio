from pathlib import Path
import subprocess
root=Path(__file__).parent
stage=root/'🗑️generated'/'trace-mounted'
source=(stage/'candidate-1.rs').read_text()
a=source.index('impl SnapshotRasterLookup for AuthenticatedRasterCache{')
b=source.index('\nimpl RetireOwned for AuthenticatedRasterCache',a)
lookup=source[a:b]
harness='''use std::sync::Arc;
#[derive(Copy,Clone,PartialEq,Eq)] struct SnapshotRasterRevision {issuer:u64,generation:u64,canonical:[u8;32]}
#[derive(Copy,Clone,Debug,PartialEq,Eq)] struct ScopedRasterNode {subtree_end:usize,keep_trace:bool}
struct Scope { nodes:Vec<u32> }
impl Scope {fn node(&self,index:usize)->Option<ScopedRasterNode>{let n=*self.nodes.get(index)?;Some(ScopedRasterNode{subtree_end:(n>>1) as usize,keep_trace:n&1!=0})}}
struct Roots {selected:Scope}
struct PagedRaster;
struct DrawingRasterBlobReference;
impl DrawingRasterBlobReference {fn checked(&self)->Result<(),()>{Ok(())}}
struct AuthenticatedRasterCache {revision:SnapshotRasterRevision,roots:Roots}
impl AuthenticatedRasterCache {fn exact_raster(&self,_:usize,_:())->Option<&Arc<PagedRaster>>{None}}
trait SnapshotRasterLookup {fn covers(&self,revision:SnapshotRasterRevision)->bool;fn raster(&self,revision:SnapshotRasterRevision,index:usize,reference:&DrawingRasterBlobReference)->Option<&Arc<PagedRaster>>;fn scoped_raster_node(&self,revision:SnapshotRasterRevision,ordinal:usize)->Option<ScopedRasterNode>;}
'''+lookup+'''
#[test] fn exact_revision_roster_lookup(){
 let rev=SnapshotRasterRevision{issuer:2,generation:3,canonical:[7;32]};let cache=AuthenticatedRasterCache{revision:rev,roots:Roots{selected:Scope{nodes:vec![9,8,2]}}};
 assert!(cache.covers(rev));assert_eq!(cache.scoped_raster_node(rev,0),Some(ScopedRasterNode{subtree_end:4,keep_trace:true}));assert_eq!(cache.scoped_raster_node(rev,1),Some(ScopedRasterNode{subtree_end:4,keep_trace:false}));assert_eq!(cache.scoped_raster_node(rev,3),None);
 for other in [SnapshotRasterRevision{issuer:4,..rev},SnapshotRasterRevision{generation:4,..rev},SnapshotRasterRevision{canonical:[8;32],..rev}] {assert!(!cache.covers(other));assert_eq!(cache.scoped_raster_node(other,0),None);assert!(cache.raster(other,0,&DrawingRasterBlobReference).is_none());}
}
'''
(stage/'lookup-harness.rs').write_text(harness)
subprocess.run(['repo','capacity','run','--memory=256','--','repo','tools','exec','--light','rustc','--','--edition=2021','--test',str(stage/'lookup-harness.rs'),'-o',str(stage/'lookup-harness')],check=True)
subprocess.run([str(stage/'lookup-harness')],check=True)
