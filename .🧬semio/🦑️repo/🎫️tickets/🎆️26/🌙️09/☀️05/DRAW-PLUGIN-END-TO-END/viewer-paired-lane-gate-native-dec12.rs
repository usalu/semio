/** 🧪 Borrows only two completed owners carrying the exact source and job. */
#[test]
fn mounted_viewer_paired_lane_gate_rejects_partial_and_stale() {
    let source=SceneIdentity{instance:880001,base:13,generation:21,revision:[7;32]};
    let mut stale=source;stale.generation+=1;
    let grant=TEST_GRANT;
    let make=|bytes:&[u8],source,build| {
        let payload=SceneLaneBytes::try_from_slice(bytes).unwrap();
        let count=payload.len().div_ceil(semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES-3);
        OwnedLane::admit(source,build,payload,Vec::with_capacity(count),grant).ok().unwrap().0
    };
    let mut layers=make(b"[]",source,41);
    let mut sources=make(b"[[\"image\",\"data:image/png;base64,AA==\"]]",source,41);
    assert!(viewer_lane_pair::viewer_lane_pair(source,41,&layers,&sources).is_none());
    for _ in 0..100 { if layers.ready(){break} assert!(layers.step(source,41,4096,grant).result.is_ok()); }
    assert!(layers.ready());
    assert!(viewer_lane_pair::viewer_lane_pair(source,41,&layers,&sources).is_none());
    assert!(viewer_lane_pair::viewer_lane_pair(source,41,&layers,&layers).is_none());
    for _ in 0..100 { if sources.ready(){break} assert!(sources.step(source,41,4096,grant).result.is_ok()); }
    assert!(sources.ready());
    let pair=viewer_lane_pair::viewer_lane_pair(source,41,&layers,&sources).unwrap();
    assert_eq!(pair.layers.lane.len(),2);
    assert!(pair.raster_sources.lane.len()>2);
    assert!(viewer_lane_pair::viewer_lane_pair(stale,41,&layers,&sources).is_none());
    assert!(viewer_lane_pair::viewer_lane_pair(source,42,&layers,&sources).is_none());
    let path=std::env::var("DRAW_VIEWER_PAIR_CASES").unwrap();
    let rows:serde_json::Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for row in rows.as_array().unwrap() {
        let mut left=make(b"[]",source,41);
        let mut right_source=source;right_source.generation+=row["sourcesGenerationDelta"].as_u64().unwrap();
        let right_build=row["sourcesBuild"].as_u64().unwrap();
        let mut right=make(b"[[\"image\",\"data:image/png;base64,AA==\"]]",right_source,right_build);
        for (owner,key,identity,build) in [(&mut left,"layersReady",source,41),(&mut right,"sourcesReady",right_source,right_build)] {
            if row[key].as_bool().unwrap() {
                for _ in 0..100 { if owner.ready(){break} assert!(owner.step(identity,build,4096,grant).result.is_ok()); }
                assert!(owner.ready());
            }
        }
        let mut requested=source;requested.generation+=row["generationDelta"].as_u64().unwrap();
        let other=if row["alias"].as_bool().unwrap(){&left}else{&right};
        assert_eq!(viewer_lane_pair::viewer_lane_pair(requested,row["build"].as_u64().unwrap(),&left,other).is_some(),row["expected"].as_bool().unwrap(),"{}",row["name"]);
        let _=(left.into_parts(),right.into_parts());
    }
    let (a,b)=(layers.into_parts(),sources.into_parts());
    assert_eq!(a.0.len(),2);assert!(b.0.len()>2);
}
