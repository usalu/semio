//! 🧪️ Portable authored style metadata and original borrowed labels share the canonical paragraph owner.
use crate::*;
use semio_s_artifact_layout_layout_model::{CharacterStyle,TextStyleRun};
use semio_framework_value::{retained_clone::RetainedCloneGrant,retirement::controlled::ControlledRetirement};
use semio_framework_value_clone_source_testing::drive::drive_reply;
fn effect_turn<R:'static>(grant:RetainedCloneGrant,mut step:impl FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>)->(R,semio_framework_value::RetainedCloneProgress))->R{
    drive_reply(grant,1024,|answer|answer.as_ref().map_or_else(semio_framework_value::ValueError::retained_progress,|(_,receipt)|*receipt),|effect,reply,recover|{
        assert!(!recover);
        Ok(reply.complete(Ok(step(effect))))
    }).result.unwrap().0
}
fn advance(state:&mut LayoutParagraphState,doc:&LayoutSnapshot,grant:RetainedCloneGrant)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{
    effect_turn(grant,|effect|{let turn=state.advance_one_funded(doc,None,effect);(turn,state.last_receipt())})
}
fn advance_external(state:&mut LayoutParagraphState,doc:&LayoutSnapshot,index:usize,text:&str,grant:RetainedCloneGrant)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{
    effect_turn(grant,|effect|{let turn=state.advance_external_funded(doc,index,text,effect);(turn,state.last_receipt())})
}
fn retire(value:LayoutParagraphState){
    let mut owner=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("controlled paragraph"));
    for _ in 0..1_000_000{
        if owner.terminal_is_empty(){return}
        let body=4096;
        let d=owner.selected_demand(body).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
        drive_reply(grant,1024,|answer|answer.as_ref().map_or_else(semio_framework_value::OriginalRetirementFailure::retained_progress,|step:&semio_framework_value::RetainedCloneStep|step.progress()),|effect,reply,_|{
            Ok(match owner.step(body,effect){
                semio_framework_value::RetainedWorkPoll::Pending{..}=>reply.pending(),
                semio_framework_value::RetainedWorkPoll::Complete(turn)=>reply.complete(turn.result),
            })
        }).result.unwrap();
    }
    panic!("paragraph retirement did not terminate")
}
fn original_font_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:128}}
fn first(state:&mut LayoutParagraphState,doc:&LayoutSnapshot)->LayoutParagraphGlyph{for _ in 0..1000000{match advance(state,doc,original_font_grant()).unwrap(){LayoutParagraphTurn::Glyph(glyph)=>return glyph,LayoutParagraphTurn::Pending=>{},LayoutParagraphTurn::Complete=>panic!("expected real glyph")}}panic!("paragraph did not terminate");}
#[test]fn portable_authored_style_metadata_borrows_original_families(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();for row in fixture["styles"].as_array().unwrap(){let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();doc.paragraph_styles[0].font_family="Share Tech Mono".into();doc.paragraph_styles[0].font_weight=400;let mut second=doc.paragraph_styles[0].clone();second.id="p2".into();second.font_family="Kelly Slab".into();second.font_weight=600;doc.paragraph_styles.push(second);doc.character_styles.clear();doc.character_styles.push(CharacterStyle{id:"c1".into(),name:None,font_family:Some("Anta".into()),font_size:None,font_weight:Some(700),italic:Some(true),color:None,tracking:None});doc.character_styles.push(CharacterStyle{id:"c2".into(),name:None,font_family:None,font_size:None,font_weight:None,italic:None,color:None,tracking:None});doc.stories[0].content="A".into();doc.stories[0].style_runs.clear();let paragraph=row["paragraph"].as_u64().map(|n|n as usize);let character=row["character"].as_u64().map(|n|n as usize);if character.is_some()||paragraph!=Some(0){doc.stories[0].style_runs.push(TextStyleRun{start:0,end:1,paragraph_style_id:paragraph.map(|n|doc.paragraph_styles[n].id.clone()),character_style_id:character.map(|n|doc.character_styles[n].id.clone())});}let mut state=LayoutParagraphState::new();if row["kind"]=="label"{state.begin_label("A".into(),0.0,0.0,11.0,[0.0,0.0,0.0,1.0],0.0,[0.0,0.0],100.0).unwrap();}else{state.begin_story_box(&doc,0,[0.0,0.0],100.0,0.0,[0.0,0.0]).unwrap();}let glyph=first(&mut state,&doc);let style=state.glyph_style(&doc,glyph.source,glyph.glyph).unwrap();assert_eq!(style.family,row["expected"]["family"].as_str().unwrap());assert_eq!(style.weight as u64,row["expected"]["weight"].as_u64().unwrap());assert_eq!(style.italic,row["expected"]["italic"].as_bool().unwrap());let expected=character.and_then(|n|doc.character_styles[n].font_family.as_deref()).unwrap_or_else(||doc.paragraph_styles[paragraph.unwrap_or(0)].font_family.as_str());if row["kind"]!="label"{assert_eq!(style.family.as_ptr(),expected.as_ptr());}retire(state);}}
#[test]fn borrowed_external_source_preserves_identity_and_clusters(){let doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();let content=String::from("AB");let changed=content.clone();let mut state=LayoutParagraphState::new();state.begin_external_label(7,&content,[0.0,0.0],11.0,[0.0,0.0,0.0,1.0],100.0).unwrap();for _ in 0..1000000{if let LayoutParagraphTurn::Glyph(glyph)=advance_external(&mut state,&doc,7,&content,original_font_grant()).unwrap(){let cluster=state.external_cluster(7,&content,glyph.source,glyph.glyph).unwrap();assert_eq!(cluster.text,"A");assert_eq!(cluster.text.as_ptr(),content.as_ptr());assert!(advance_external(&mut state,&doc,7,&changed,original_font_grant()).is_err());assert!(advance_external(&mut state,&doc,8,&content,original_font_grant()).is_err());retire(state);return;}}panic!("borrowed paragraph did not yield glyph");}
#[test]fn zero_area_inset_is_an_empty_paragraph(){let doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();let mut state=LayoutParagraphState::new();state.begin_story_box(&doc,0,[0.0,0.0],0.0,0.0,[0.0,0.0]).unwrap();for _ in 0..1000{match advance(&mut state,&doc,original_font_grant()).unwrap(){LayoutParagraphTurn::Complete=>{assert_eq!(state.line_count(0).unwrap(),0);retire(state);return;},LayoutParagraphTurn::Glyph(_)=>panic!("zero area published a glyph"),LayoutParagraphTurn::Pending=>{}}}panic!("empty paragraph did not terminate");}

#[path="🧵️flow/🦀️.rs"]mod flow;

#[test]fn borrowed_link_labels_match_portable_prefix_and_selected_font_metrics(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔗️label.json")).unwrap();let mut state=LayoutParagraphState::new();for row in fixture["cases"].as_array().unwrap(){let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();doc.links[0].artifact_kind=row["text"].as_str().unwrap().into();let b=&row["bounds"];let bounds=semio_s_artifact_layout_layout_model::LayoutBounds{x:b["x"].as_f64().unwrap(),y:b["y"].as_f64().unwrap(),width:b["width"].as_f64().unwrap(),height:b["height"].as_f64().unwrap(),rotation:b["rotation"].as_f64().unwrap()};let source=state.test_source_count();state.begin_link_label(&doc,0,&bounds).unwrap();let changed=doc.clone();assert!(advance(&mut state,&changed,original_font_grant()).is_err());let mut rows=Vec::new();for _ in 0..1000000{match advance(&mut state,&doc,original_font_grant()).unwrap(){LayoutParagraphTurn::Pending=>{},LayoutParagraphTurn::Glyph(glyph)=>rows.push(glyph),LayoutParagraphTurn::Complete=>break}}assert!(!state.has_active());let expected:Vec<_>=row["expected"].as_str().unwrap().chars().collect();assert_eq!(rows.len(),expected.len());let mut actual=String::new();let mut x=bounds.x+4.0;for (published,scalar) in rows.iter().zip(expected){let glyph=state.glyph(source,published.glyph).unwrap();let font=ttf_parser::Face::parse(scene::text_fonts::export_font_source(glyph.face).unwrap(),0).unwrap();let oracle=font.glyph_index(scalar).unwrap();assert_eq!(glyph.glyph,oracle.0);assert!((glyph.origin[0]-x).abs()<0.000001);assert!((glyph.origin[1]-(bounds.y+15.0)).abs()<0.000001);assert_eq!(published.rotation,bounds.rotation as f32);let cluster=state.glyph_cluster(&doc,source,published.glyph).unwrap();assert_eq!(cluster.text.as_ptr(),doc.links[0].artifact_kind[cluster.range.clone()].as_ptr());if cluster.first_glyph{actual.push_str(cluster.text);}x+=f64::from(font.glyph_hor_advance(oracle).unwrap())*11.0/f64::from(font.units_per_em());}assert_eq!(actual,row["expected"].as_str().unwrap());}retire(state);}

#[test]fn story_admission_keeps_source_count_storage_unallocated_until_original_work(){let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();doc.stories[0].content="A".into();doc.stories[0].style_runs=(0..4097).map(|_|TextStyleRun{start:0,end:1,paragraph_style_id:None,character_style_id:None}).collect();let mut state=LayoutParagraphState::new();let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||state.begin_story_box(&doc,0,[0.0,0.0],100.0,0.0,[0.0,0.0]));result.unwrap();assert_eq!(physical.requested_bytes,0);assert_eq!(physical.released_bytes,0);let zero=RetainedCloneGrant{maximum_items:0,..original_font_grant()};let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||advance(&mut state,&doc,zero));assert!(matches!(result.unwrap(),LayoutParagraphTurn::Pending));assert_eq!(state.last_receipt(),Default::default());assert_eq!(physical.requested_bytes,0);assert_eq!(physical.released_bytes,0);retire(state);}

#[test]
fn text_admission_batches_keep_original_item_and_work_receipts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🎟️admission-batch.json")).unwrap();
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut previous = None;
    for row in fixture["cases"].as_array().unwrap() {
        let mut state = LayoutParagraphState::new();
        state.begin_label("AB".into(), 0.0, 0.0, 11.0, [0.0, 0.0, 0.0, 1.0], 0.0, [0.0, 0.0], 100.0).unwrap();
        let mut grant = original_font_grant();
        grant.maximum_items = row["items"].as_u64().unwrap() as usize;
        let mut calls = 0usize;
        let mut witnessed_batch = false;
        let mut peak = (0usize, 0u128);
        let glyph = loop {
            calls += 1;
            assert!(calls <= row["maxCalls"].as_u64().unwrap() as usize);
            let (turn, receipt, work) = effect_turn(grant, |effect| {
                let turn = state.advance_one_funded(&doc, None, effect);
                let receipt = state.last_receipt();
                ((turn, receipt, effect.performed_work()), receipt)
            });
            assert!(receipt.copied_items <= grant.maximum_items);
            peak = peak.max((receipt.copied_items, work));
            witnessed_batch |= receipt.copied_items >= 1 && work >= 64 * receipt.copied_items as u128;
            match turn.unwrap() {
                LayoutParagraphTurn::Pending => {},
                LayoutParagraphTurn::Complete => panic!("expected a glyph"),
                LayoutParagraphTurn::Glyph(glyph) => {
                    let value = state.glyph(glyph.source, glyph.glyph).unwrap();
                    break (value.face, value.glyph, value.source_at, value.origin, value.advance);
                }
            }
        };
        if let Some((expected, single_calls)) = previous {
            assert_eq!(glyph, expected);
            assert!(witnessed_batch, "no batched receipt: peak (items, work) {peak:?} after {calls} calls against {single_calls} single calls");
            assert!(calls <= single_calls);
        } else {
            previous = Some((glyph, calls));
        }
        retire(state);
    }
}

#[test]
fn bold_repeats_the_drawn_contour_once_per_shared_offset(){
    let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🖋️synthesis.json")).unwrap();
    let point=|value:&serde_json::Value,offset:&serde_json::Value|[value[0].as_f64().unwrap()+offset[0].as_f64().unwrap(),value[1].as_f64().unwrap()+offset[1].as_f64().unwrap()];
    let step=|row:&serde_json::Value,offset:&serde_json::Value|match row["kind"].as_str().unwrap(){"move"=>semio_framework_2d_engine::PathSegment::Move{to:point(&row["to"],offset)},"line"=>semio_framework_2d_engine::PathSegment::Line{to:point(&row["to"],offset)},_=>semio_framework_2d_engine::PathSegment::Close};
    let still=serde_json::json!([0,0]);
    let contour:Vec<_>=corpus["contour"].as_array().unwrap().iter().map(|row|step(row,&still)).collect();
    for case in corpus["cases"].as_array().unwrap(){
        let painted:Vec<_>=(0..).map_while(|at|weighted_segment(contour.len(),corpus["size"].as_f64().unwrap(),case["weight"].as_u64().unwrap() as u32,at,|step|contour.get(step))).collect();
        let expected:Vec<_>=case["offsets"].as_array().unwrap().iter().flat_map(|offset|corpus["contour"].as_array().unwrap().iter().map(move|row|step(row,offset))).collect();
        assert_eq!(painted.len(),expected.len(),"{}",case["name"]);
        for (actual,wanted) in painted.iter().zip(&expected){
            match (actual,wanted){
                (semio_framework_2d_engine::PathSegment::Move{to:a},semio_framework_2d_engine::PathSegment::Move{to:b})|(semio_framework_2d_engine::PathSegment::Line{to:a},semio_framework_2d_engine::PathSegment::Line{to:b})=>assert!((a[0]-b[0]).abs()<1e-9&&(a[1]-b[1]).abs()<1e-9,"{}: {a:?} != {b:?}",case["name"]),
                (a,b)=>assert_eq!(a,b,"{}",case["name"]),
            }
        }
    }
    assert!(weighted_segment(0,20.0,700,0,|_|None).is_none());
}
