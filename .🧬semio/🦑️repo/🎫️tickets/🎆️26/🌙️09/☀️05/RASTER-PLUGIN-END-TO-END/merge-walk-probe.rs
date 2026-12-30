extern crate self as semio_s_artifact_raster_raster_model;
#[derive(Debug)] pub enum RasterLayerNode { Pixel, Group { children: Vec<RasterLayerNode> } }
mod walk { include!(env!("SEMIO_MERGE_WALK_PATH")); }
use walk::{MergeWalk, WalkStep};
fn main() {
 let nodes=vec![RasterLayerNode::Pixel,RasterLayerNode::Group{children:vec![RasterLayerNode::Pixel,RasterLayerNode::Group{children:vec![RasterLayerNode::Pixel]}]},RasterLayerNode::Pixel];
 let mut job=MergeWalk::default(); let mut seen=Vec::new(); let mut steps=0;
 loop { steps+=1; assert!(steps<100); match job.step(&nodes).unwrap() {WalkStep::Node=>seen.push(job.path().to_vec()),WalkStep::Continue=>{},WalkStep::Done=>break} }
 assert_eq!(seen,vec![vec![0],vec![1],vec![1,0],vec![1,1],vec![1,1,0],vec![2]]);
 assert!(matches!(job.step(&nodes),Ok(WalkStep::Done)));
 let mut empty=MergeWalk::default(); assert!(matches!(empty.step(&[]),Ok(WalkStep::Done)));
 let mut changed=MergeWalk::default(); assert!(matches!(changed.step(&nodes),Ok(WalkStep::Node))); assert!(changed.step(&[]).is_err());
 let mut deep=RasterLayerNode::Pixel; for _ in 0..34 {deep=RasterLayerNode::Group{children:vec![deep]};}
 let mut depth_job=MergeWalk::default(); let deep_nodes=[deep]; let mut refused=false;
 for _ in 0..100 { if depth_job.step(&deep_nodes).is_err() {refused=true;break;} } assert!(refused);
 println!("{:?}",seen);
}
