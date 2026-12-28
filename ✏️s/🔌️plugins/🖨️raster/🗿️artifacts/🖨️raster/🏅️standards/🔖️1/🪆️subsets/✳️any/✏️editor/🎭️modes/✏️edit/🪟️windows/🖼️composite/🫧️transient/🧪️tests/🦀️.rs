//! 🧪️ The actual ephemeral owner admits the longest stroke within its existing physical envelope: its sealed pages are shared, never counted again.
use super::*;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::{PaintStroke,RasterBrush,RasterStrokePoint,RASTER_STROKE_MAXIMUM_LEAF_POINTS};
#[test]
fn the_longest_stroke_fits_the_actual_ephemeral_store_envelope(){
 let law:semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("fixture.json")).unwrap();let count=|value:&semio_framework_value::serde_json::Value|value.as_u64().unwrap()as usize;assert_eq!(RASTER_STROKE_PAGE_POINTS,count(&law["pagePoints"]));assert_eq!(RASTER_STROKE_MAXIMUM_LEAF_POINTS,count(&law["maximumPoints"]));assert_eq!(size_of::<RasterStrokePoint>(),count(&law["pointBytes"]));assert_eq!(protocol::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES,count(&law["maximumItemBytes"]));
 for row in law["cases"].as_array().unwrap(){let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let grant=semio_plugin::artifact_app_laws::OriginalWorkFixture::stock();let seed=semio_framework_value::SharedUtf8::from("actor:stroke");let point=RasterStrokePoint{ pressure: 255,x:1.0,y:2.0};let points=vec![point;count(&row["tail"])];let pages=(0..count(&row["pages"])).map(|_|RasterStrokePage::new(vec![point;RASTER_STROKE_PAGE_POINTS])).collect::<Vec<_>>();let leaf=PaintStroke{layer_id:"p".into(),target:"pixels".into(),tool:"brush".into(),brush:RasterBrush{ pressure_size: false, pressure_opacity: false,size:1.0,hardness:1.0,opacity:1.0,color:vec![1.0,0.0,0.0,1.0]},points,selection:None,split:None};let value=RasterCompositeWindowTransientMutation::Snapshot{transient:RasterCompositeWindowTransient{stroke:Some(Box::new(RasterStrokeToolState{gesture:"press".into(),states:vec!["painting".into()],authoring_seed:seed,transaction:protocol::TransactionRef{id:"stroke".into(),tool:"paintStroke".into()},stroke:leaf,pages,refused:false,preview:None})),closed:None}};let result=RasterCompositeWindowTransientMutation::footprint(&value);assert_eq!(result.is_ok(),row["admitted"].as_bool().unwrap());if let Ok(footprint)=result{assert!(footprint.is_admissible());assert!(footprint.retained_bytes<65536);}caller.retire_owned(value,grant);caller.finish();}
}

#[test]
fn sealing_shares_pages_and_keeps_every_sample_in_order(){
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let grant=semio_plugin::artifact_app_laws::OriginalWorkFixture::stock();
    let authoring_seed=semio_framework_value::SharedUtf8::from("actor:stroke");
    let point=|index:usize|RasterStrokePoint{ pressure: 255,x:index as f64,y:0.5};
    let leaf=PaintStroke{layer_id:"p".into(),target:"pixels".into(),tool:"brush".into(),brush:RasterBrush{ pressure_size: false, pressure_opacity: false,size:1.0,hardness:1.0,opacity:1.0,color:vec![1.0,0.0,0.0,1.0]},points:Vec::new(),selection:None,split:None};
    let mut state=RasterStrokeToolState{gesture:"press".into(),states:vec!["painting".into()],authoring_seed,transaction:protocol::TransactionRef{id:"stroke".into(),tool:"paintStroke".into()},stroke:leaf,pages:Vec::new(),refused:false,preview:None};
    for tick in 0..100{state.stroke.points.extend((tick*16..(tick+1)*16).map(point));state.seal();assert!(state.stroke.points.len()<RASTER_STROKE_PAGE_POINTS);}
    assert_eq!(state.point_count(),1600);assert_eq!(state.last_point(),Some(point(1599)));
    let whole=state.leaf();assert_eq!(whole.points,(0..1600).map(point).collect::<Vec<_>>());
    let pages=state.pages.clone();
    assert!(pages.iter().zip(&state.pages).all(|(left,right)|left.points.addr()==right.points.addr()));
    caller.retire_owned(pages,grant);caller.retire_owned(whole,grant);caller.retire_owned(state,grant);caller.finish();
}

#[test]
fn preview_alias_preserves_original_snapshot_until_its_last_lease_closes() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot;
    use std::sync::Arc;

    let law: semio_framework_value::serde_json::Value =
        semio_framework_value::serde_json::from_str(include_str!("fixture.json")).unwrap();
    let row = &law["preview"];
    let revision = [row["baseRevisionByte"].as_u64().unwrap() as u8; 32];
    let other_revision = [row["differentRevisionByte"].as_u64().unwrap() as u8; 32];
    let id = row["documentId"].as_str().unwrap();
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut snapshot = empty_raster_snapshot();
    snapshot.id = id.into();
    let owner = Arc::new(snapshot);
    let address = Arc::as_ptr(&owner);
    let preview = RasterStrokePreview { base_revision: revision, snapshot: ArcLease::new(owner) };
    let alias = preview.clone();
    assert_eq!(preview, alias);
    let seed = semio_framework_value::SharedUtf8::from("actor:stroke");
    let window = RasterCompositeWindowTransient {
        stroke: Some(Box::new(RasterStrokeToolState {
            gesture: "press".into(),
            states: vec!["painting".into()],
            authoring_seed: seed,
            transaction: protocol::TransactionRef { id: "stroke".into(), tool: "paintStroke".into() },
            stroke: PaintStroke {
                layer_id: "p".into(),
                target: "pixels".into(),
                tool: "brush".into(),
                brush: RasterBrush { pressure_size: false, pressure_opacity: false, size: 1.0, hardness: 1.0, opacity: 1.0, color: vec![1.0, 0.0, 0.0, 1.0] },
                points: Vec::new(),
                selection: None,
                split: None,
            },
            pages: Vec::new(),
            refused: false,
            preview: Some(alias),
        })),
        closed: None,
    };

    caller.retire_owned(preview, grant);
    let rendered = cached_stroke_preview(&window, &revision).expect("the window still owns its preview");
    assert_eq!(rendered as *const _, address);
    assert_eq!(rendered.id, id);
    assert!(cached_stroke_preview(&window, &other_revision).is_none());
    caller.retire_owned(window, grant);
    caller.finish();
}
