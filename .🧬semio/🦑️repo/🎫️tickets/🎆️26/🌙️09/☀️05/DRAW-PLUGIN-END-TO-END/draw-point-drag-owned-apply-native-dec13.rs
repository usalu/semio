use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment, create_drawing_path_layer, identity::DrawingIdentity, snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::{drag_path_points,DrawingPathPointTarget};
use semio_framework_value_persistent::list::PagedList;
use std::mem::ManuallyDrop;
use std::time::Instant;

extern crate semio_os_kernel as protocol;
type Segments = PagedList<PathSegment,{usize::MAX}>;
enum DrawingRetirementOwner { SegmentCollections(PagedList<Segments,{usize::MAX}>), }

struct Baseline { retire_pending: ManuallyDrop<Option<DrawingRetirementOwner>>, admitted: Option<usize> }
struct Candidate { retire_pending: ManuallyDrop<Option<DrawingRetirementOwner>>, admitted: Option<usize> }

fn geometry(snapshot: &DrawingSnapshot) -> &Segments {
    let DrawingLayerNode::Path(path)=&snapshot.layers[0] else { panic!("Missing path") };
    &path.segments
}
fn owner(pending: ManuallyDrop<Option<DrawingRetirementOwner>>) -> Option<PagedList<Segments,{usize::MAX}>> {
    ManuallyDrop::into_inner(pending).map(|DrawingRetirementOwner::SegmentCollections(paths)|paths)
}
fn source(count:i32) -> DrawingSnapshot {
    let mut segments=vec![PathSegment::Move{to:[0.0,0.0]}];
    segments.extend((1..count).map(|index|PathSegment::Line{to:[f64::from(index),0.0]}));
    let path=create_drawing_path_layer(DrawingIdentity::admit("curve".into()).unwrap(),"curve",segments.into());
    DrawingSnapshot{layers:vec![path].into(),..Default::default()}
}

fn main() {
    for count in [8,32768] {
        let doc=source(count);
        for (id,shift,index) in [("curve",8.0,1),("curve",0.0,1),("curve",8.0,count as usize),("missing",8.0,1)] {
            let mutation:DrawingMutation=drag_path_points(vec![DrawingPathPointTarget{layer_id:id.into(),index,point:PathPoint::Anchor}].into(),shift,0.0);
            let mut a=doc.clone();
            let original_a=geometry(&a).get(0).unwrap() as *const _ as usize;
            let mut b=doc.clone();
            let original_b=geometry(&b).get(0).unwrap() as *const _ as usize;
            let mut before=Baseline{retire_pending:ManuallyDrop::new(None),admitted:None};
            let mut after=Candidate{retire_pending:ManuallyDrop::new(None),admitted:None};
            let start=Instant::now();
            let old_result=before.apply_selection_transform(&mut a,&mutation);
            let old_us=start.elapsed().as_micros();
            let start=Instant::now();
            let new_result=after.apply_selection_transform(&mut b,&mutation);
            let new_us=start.elapsed().as_micros();
            assert_eq!(old_result,new_result);
            assert_eq!(a,b);
            let old_paths=owner(before.retire_pending);
            let new_paths=owner(after.retire_pending);
            assert_eq!(old_paths,new_paths);
            if id=="curve" && shift==8.0 && index==1 {
                assert!(old_result.is_ok());
                assert_eq!(geometry(&a)[1],PathSegment::Line{to:[9.0,0.0]});
                assert_ne!(before.admitted,Some(geometry(&a).get(0).unwrap() as *const _ as usize));
                assert_eq!(after.admitted,Some(geometry(&b).get(0).unwrap() as *const _ as usize));
                assert_eq!(new_paths.as_ref().unwrap().len(),1);
                assert_eq!(old_paths.unwrap()[0].get(0).unwrap() as *const _ as usize,original_a);
                assert_eq!(new_paths.unwrap()[0].get(0).unwrap() as *const _ as usize,original_b);
                println!("{count} segments: original owner {old_us} us, staged owner {new_us} us, staged candidate adopted the exact allocation");
            } else {
                assert!(old_paths.is_none() && new_paths.is_none());
            }
        }
    }
}
