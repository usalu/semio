
    #[test]
    fn reference_and_layer_snapshots_are_reused_across_turns() {
        let mut model = house_with_sheets();
        add(&mut model);
        let source = fixture();
        let paper = &source["window"];
        let crop = &source["crop"];
        let window = PaperRect { x: number(&paper["x"]), y: number(&paper["y"]), width: number(&paper["width"]), height: number(&paper["height"]) };
        let map = ViewMap { min_x: number(&crop["min"][0]), max_y: number(&crop["max"][1]), mm: 1000.0 / number(&source["scale"]) };
        let viewport = PlacedViewport {
            viewport: "underlay-test".into(), view: "v-plan-st-ground".into(), label: "Plan".into(),
            kind: Some(ViewKind::Plan), scale: number(&source["scale"]) as u32, window, map, empty: false, cropped: true, north: None, table: None,
        };
        let sheet = SheetLayout { width: 420.0, height: 297.0, viewports: vec![viewport], ..Default::default() };
        for (view_id, _) in model.views.iter() {
            let expected = underlays::shown_in(&model, view_id).into_iter().map(|reference| (reference.underlay.order, reference.id.to_owned())).collect::<Vec<_>>();
            let mut found = (0..model.underlays.len()).filter_map(|index| underlays::visible_at(&model, view_id, index)).map(|(id, order)| (order, id.to_owned())).collect::<Vec<_>>();
            found.sort();
            assert_eq!(found, expected, "{view_id}");
        }
        let expected = underlays::shown_in(&model, "v-plan-st-ground").into_iter().map(|reference| reference.id.to_owned()).collect::<Vec<_>>();
        let mut vectors = SheetVectors::default();
        assert!(!vectors.advance(&model, &sheet, 1).unwrap());
        for _ in 0..4096 {
            if vectors.visible.as_ref().unwrap().complete { break; }
            assert!(!vectors.advance(&model, &sheet, 1).unwrap());
        }
        let visible = vectors.visible.as_ref().unwrap();
        assert!(visible.complete);
        assert_eq!(visible.queue.keys().map(|(_, id)| id.clone()).collect::<Vec<_>>(), expected);
        for _ in 0..4096 {
            if vectors.layers.as_ref().is_some_and(|layers| layers.ready) { break; }
            assert!(!vectors.advance(&model, &sheet, 1).unwrap());
        }
        let id = vectors.visible.as_ref().unwrap().current.as_ref().unwrap().clone();
        let ids_ptr = vectors.visible.as_ref().unwrap().current.as_ref().unwrap().as_ptr();
        let reference = underlays::placed_by_id(&model, &id).unwrap();
        let layers = vectors.layers.as_ref().expect("drawing layers");
        assert!(layers.ready);
        assert_eq!(layers.styles, underlays::layer_styles(&reference));
        assert_eq!(layers.hidden, underlays::hidden_layers(&reference));
        let styles_ptr = layers.styles.as_ptr();
        assert!(!vectors.advance(&model, &sheet, 1).unwrap());
        assert_eq!(vectors.visible.as_ref().unwrap().current.as_ref().unwrap().as_ptr(), ids_ptr);
        assert_eq!(vectors.layers.as_ref().unwrap().styles.as_ptr(), styles_ptr);
    }
