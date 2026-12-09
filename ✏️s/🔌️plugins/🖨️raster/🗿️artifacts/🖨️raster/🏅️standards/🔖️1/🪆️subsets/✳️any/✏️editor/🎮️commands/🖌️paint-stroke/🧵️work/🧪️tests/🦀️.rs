//! 🧪️ A stroke at its point limit rolls over into a continued stroke: the full leaf is committed, the next leaf starts at its last sample and no sample is dropped.
use super::*;

fn point(index:usize)->RasterStrokePoint{RasterStrokePoint{x:index as f64+0.5,y:(index%7) as f64+0.5}}

fn leaf(points:Vec<RasterStrokePoint>)->PaintStrokeLeaf{PaintStrokeLeaf{layer_id:"paint".into(),target:"pixels".into(),tool:"brush".into(),brush:RasterBrush{size:4.0,hardness:1.0,opacity:1.0,color:vec![1.0,0.0,0.0,1.0]},points,selection:None}}

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}

fn run(open:usize,incoming:usize)->(Vec<RasterStrokePoint>,Vec<RasterStrokePoint>,Option<usize>){
    let mut work=PaintStrokeWork::default();
    *work.operation=Some(RasterMutation::PaintStroke(leaf((0..open).map(point).collect())));
    work.columns.points=(open..open+incoming).map(point).collect();work.stage=8;
    while work.stage==8{work.append(1024,grant(),&mut||true).result.unwrap();}
    let overflow=work.overflow_at;
    if overflow.is_some(){
        assert_eq!(work.stage,21);work.reserve_carry().unwrap();
        while work.stage==22{work.carry_tail(1024,grant(),&mut||true).result.unwrap();}
        work.roll_over().unwrap();
    }
    assert_eq!(work.stage,9);
    let RasterMutation::PaintStroke(current)=work.operation.take().unwrap()else{unreachable!()};
    let committed=work.committed.take().map(|mutation|match mutation{RasterMutation::PaintStroke(full)=>full.points,_=>unreachable!()}).unwrap_or_default();
    std::mem::forget(work);
    (committed,current.points,overflow)
}

#[test]
fn a_stroke_below_its_limit_keeps_growing_in_one_leaf(){
    let (committed,current,overflow)=run(10,20);
    assert!(committed.is_empty()&&overflow.is_none());
    assert_eq!(current,(0..30).map(point).collect::<Vec<_>>());
}

#[test]
fn a_stroke_past_its_limit_rolls_over_without_dropping_a_sample(){
    let (committed,current,overflow)=run(RASTER_STROKE_MAXIMUM_POINTS-8,60);
    assert_eq!(overflow,Some(8));
    assert_eq!(committed,(0..RASTER_STROKE_MAXIMUM_POINTS).map(point).collect::<Vec<_>>(),"the full leaf is committed whole");
    assert_eq!(current,(RASTER_STROKE_MAXIMUM_POINTS-1..RASTER_STROKE_MAXIMUM_POINTS+52).map(point).collect::<Vec<_>>(),"the continued leaf starts at the last committed sample");
}

#[test]
fn a_stroke_already_full_rolls_over_at_its_first_new_sample(){
    let (committed,current,overflow)=run(RASTER_STROKE_MAXIMUM_POINTS,5);
    assert_eq!(overflow,Some(0));
    assert_eq!(committed.len(),RASTER_STROKE_MAXIMUM_POINTS);
    assert_eq!(current,(RASTER_STROKE_MAXIMUM_POINTS-1..RASTER_STROKE_MAXIMUM_POINTS+5).map(point).collect::<Vec<_>>());
}
