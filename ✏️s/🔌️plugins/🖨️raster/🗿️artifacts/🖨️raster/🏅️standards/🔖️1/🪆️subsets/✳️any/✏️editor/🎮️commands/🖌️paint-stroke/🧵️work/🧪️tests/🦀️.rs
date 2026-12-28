//! 🧪️ An open stroke's leaf takes every sample past the rasterization chunk: nothing is cut off and only repeats are skipped.
use super::*;

fn point(index:usize)->RasterStrokePoint{RasterStrokePoint{ pressure: 255,x:index as f64+0.5,y:(index%7) as f64+0.5}}

fn leaf(points:Vec<RasterStrokePoint>)->PaintStrokeLeaf{PaintStrokeLeaf{layer_id:"paint".into(),target:"pixels".into(),tool:"brush".into(),brush:RasterBrush{ pressure_size: false, pressure_opacity: false,size:4.0,hardness:1.0,opacity:1.0,color:vec![1.0,0.0,0.0,1.0]},points,selection:None,split:None}}

pub(super) fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}

#[test]
fn appending_past_the_chunk_size_cuts_no_sample(){
    let count=RASTER_STROKE_MAXIMUM_POINTS*2+5;
    let mut work=PaintStrokeWork::default();
    *work.operation=Some(RasterMutation::PaintStroke(leaf(vec![point(0)])));
    work.columns.points=std::iter::once(point(0)).chain((1..count).map(point)).collect();work.stage=8;
    let mut turns=0;
    while work.stage==8{let turn=work.append(1024,grant(),&mut||true);turn.result.unwrap();assert!(turn.work<=1024);turns+=1;}
    assert_eq!(work.stage,9);assert!(turns>=4);
    let Some(RasterMutation::PaintStroke(current))=work.operation.take()else{unreachable!()};
    assert_eq!(current.points,(0..count).map(point).collect::<Vec<_>>());
    std::mem::forget(work);
}
