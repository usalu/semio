#[test]
fn borrowed_canvas_pages_match_the_owned_reference_and_reject_bad_intervals() {
    struct Segment { start:usize, end:usize, digest:u64 }
    impl ScenePageSegment for Segment {
        fn start(&self)->usize{self.start} fn end(&self)->usize{self.end} fn digest(&self)->u64{self.digest}
    }
    let fixture:serde_json::Value=serde_json::from_str(include_str!("canvas.json")).unwrap();
    let text=fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let source=serde_json::json!([{"type":"text","text":text}]).to_string();
    let reference=semio_ui_scene::Canvas2dScene::base(12.0,-8.0,1.5,source.clone());
    let blank=||semio_ui_scene::Canvas2dScene::base(12.0,-8.0,1.5,"[]".into());
    let segment=Segment{start:0,end:source.len(),digest:window_resource::WindowResource::new("window","scene/framework.scene.canvas2d.layers/0",&source).unwrap().digest};
    let digest=u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&source),16).unwrap();
    let requests=WindowResourceRequests{window_id:"window",body_key:"body",requests:&[]};
    let first=canvas2d_surface_from_borrowed_pages("scene",blank(),&source,digest,std::slice::from_ref(&segment),"Page",None,&requests).unwrap();
    let lane=&first.children[0];
    let resource=window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.matches_owner("window","scene/framework.scene.canvas2d.layers/0"));
    let mut reader=window_resource::WindowResourceReader::new(resource);
    while let Some(index)=reader.next(){
        let request=semio_framework::TreeWindowRequest{body_key:"body".into(),node_key:resource.request_key(),open:None,offset:index,rows:1};
        let requests=WindowResourceRequests{window_id:"window",body_key:"body",requests:&[request]};
        let actual=canvas2d_surface_from_borrowed_pages("scene",blank(),&source,digest,std::slice::from_ref(&segment),"Page",None,&requests).unwrap();
        let expected=scene_surface_with_resources("scene",SurfaceKind::Canvas2d,&reference,"Page",None,&requests).unwrap();
        assert_eq!(shape(&actual),shape(&expected));
        let node=&actual.children[0].children[0];let mut text=String::new();payload(node,&mut text);
        reader.accept(window_resource::WindowResourcePage::parse(node.key.as_str()).unwrap(),&text).unwrap();
    }
    assert_eq!(reader.complete(),Some(source.as_str()));
    let bad=Segment{start:1,end:source.len(),digest:segment.digest};
    assert!(canvas2d_surface_from_borrowed_pages("scene",blank(),&source,digest,&[bad],"Page",None,&requests).is_err());
    let foreign=WindowResourceRequests{window_id:"other",body_key:"body",requests:&[]};
    let other=canvas2d_surface_from_borrowed_pages("scene",blank(),&source,digest,&[segment],"Page",None,&foreign).unwrap();
    let other=window_resource::WindowResourcePage::parse(other.children[0].children[0].key.as_str()).unwrap().resource;
    assert_ne!(other,resource);
}
