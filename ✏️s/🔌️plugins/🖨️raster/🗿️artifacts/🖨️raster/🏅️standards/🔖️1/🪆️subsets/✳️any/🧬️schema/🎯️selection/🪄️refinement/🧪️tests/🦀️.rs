use super::*;

#[derive(semio_framework_value::FromValue)]
struct Case{method:String,radius:u32,spans:Vec<[u32;3]>}
#[derive(semio_framework_value::FromValue)]
struct Colour{width:u32,height:u32,reference:[u8;4],tolerance:u8,rgba:Vec<u8>,matched:Vec<u8>}
#[derive(semio_framework_value::FromValue)]
#[value(rename_all="camelCase")]
struct Fixture{width:u32,height:u32,selection:Vec<[u32;3]>,feather_tolerance:u8,cases:Vec<Case>,colour_range:Colour}

fn fixture()->Fixture{semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🔣️.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}

fn decode(spans:&[[u32;3]],width:u32,height:u32)->(Vec<u8>,RasterSelectionBounds){
    let mut coverage=vec![0;width as usize*height as usize];let mut bounds=None;
    for[start,length,alpha]in spans{let(start,length)=(*start as usize,*length as usize);coverage[start..start+length].fill(*alpha as u8);RasterSelectionBounds::include_span(&mut bounds,start,length,width as usize);}
    (coverage,bounds.expect("the fixture selects something"))
}

#[test]
fn refinements_match_neutral_vectors_in_any_chunk_size(){
    let fixture=fixture();assert!(fixture.feather_tolerance>0);
    let(source,bounds)=decode(&fixture.selection,fixture.width,fixture.height);
    for case in &fixture.cases{
        let kind=RasterRefinement::from_method(&case.method).unwrap();let(expected,_)=decode(&case.spans,fixture.width,fixture.height);
        for chunk in [1,7,1024]{
            let mut coverage=source.clone();let mut job=RasterRefinementJob::new(fixture.width,fixture.height,bounds,kind,case.radius).unwrap();
            assert_eq!(job.storage_capacity_bytes(),RasterRefinementJob::capacity_bytes(fixture.width,fixture.height,bounds,kind,case.radius).unwrap());
            let mut previous=0;
            loop{let progress=job.advance(&mut coverage,chunk,&mut||true).unwrap();assert!(job.last_work_units()<=chunk&&job.last_write_bytes()<=chunk*2);assert!(progress.completed>=previous&&progress.completed<=progress.total);previous=progress.completed;if progress.done{assert_eq!(progress.completed,progress.total);break;}}
            assert_eq!(coverage,expected,"{} {} by {chunk}",case.method,case.radius);
        }
    }
}

#[test]
fn a_stopped_refinement_leaves_coverage_untouched_and_a_whole_canvas_stays_whole(){
    let fixture=fixture();let(source,bounds)=decode(&fixture.selection,fixture.width,fixture.height);
    let mut coverage=source.clone();let mut job=RasterRefinementJob::new(fixture.width,fixture.height,bounds,RasterRefinement::Feather,4).unwrap();
    assert!(!job.advance(&mut coverage,100,&mut||true).unwrap().done);
    assert!(!job.advance(&mut coverage,100,&mut||false).unwrap().done);assert_eq!(job.last_work_units(),0);assert_eq!(coverage,source);
    let whole=RasterSelectionBounds{left:0,top:0,right:fixture.width as usize,bottom:fixture.height as usize};
    for kind in [RasterRefinement::Grow,RasterRefinement::Shrink,RasterRefinement::Feather]{
        let mut coverage=vec![255;fixture.width as usize*fixture.height as usize];let mut job=RasterRefinementJob::new(fixture.width,fixture.height,whole,kind,5).unwrap();
        while !job.advance(&mut coverage,4096,&mut||true).unwrap().done{}
        assert!(coverage.iter().all(|value|*value==255),"{kind:?}");
    }
    assert!(RasterRefinementJob::new(8,8,whole,RasterRefinement::Grow,1).is_err());
    for radius in [0,RASTER_SELECTION_RADIUS_MAXIMUM+1]{assert!(RasterRefinementJob::new(fixture.width,fixture.height,bounds,RasterRefinement::Grow,radius).is_err());}
}

#[test]
fn the_working_window_follows_the_selection_not_the_canvas(){
    let bounds=RasterSelectionBounds{left:2000,top:2000,right:2010,bottom:2010};
    assert!(RasterRefinementJob::capacity_bytes(16384,16384,bounds,RasterRefinement::Grow,8).unwrap()<4096);
}

#[test]
fn colour_range_selects_matches_anywhere_in_chunks(){
    let colour=fixture().colour_range;let count=colour.width as usize*colour.height as usize;
    for chunk in [1,5,64]{
        let mut matched=Vec::with_capacity(count);
        while !advance_colour_range(&colour.rgba,colour.reference,colour.tolerance,count,&mut matched,chunk,&mut||true).unwrap().done{}
        assert_eq!(matched,colour.matched);
    }
    let mut uniform=Vec::new();advance_colour_range(&[255;4],[255;4],0,3,&mut uniform,8,&mut||true).unwrap();assert_eq!(uniform,[255;3]);
    assert!(advance_colour_range(&[0;12],[0;4],0,4,&mut Vec::new(),8,&mut||true).is_err());
}
