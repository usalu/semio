
#[cfg(test)]
mod fixed_map_backing_law {
    use super::*;

    fn census(node: &TreeNode) -> usize {
        let mut cursor=SurfaceSemanticCensusCursor::default();
        let mut bytes=0usize;
        loop {
            match cursor.step(node) {
                SurfaceSemanticCensusStep::Progress(delta) => bytes=bytes.checked_add(delta.bytes).unwrap(),
                SurfaceSemanticCensusStep::Complete => return bytes,
                SurfaceSemanticCensusStep::Fault(fault) => panic!("{fault:?}"),
            }
        }
    }

    fn text(value:&str)->ui_contract::UiText { ui_contract::UiText::try_from_str(value).unwrap() }

    #[test]
    fn actual_map_pages_not_logical_limit_are_priced_for_all_copies() {
        let plain:TreeNode=ui_contract::tree_item(ui_contract::Label(text("Layer"))).into();
        let baseline=census(&plain);
        for count in [0,1,32] {
            let mut map=ui_contract::UiFixedMap::default();
            for index in 0..count { map.try_push(text(&format!("key{index:02}")),text("value")).unwrap(); }
            let allocated=map.allocated_bytes();
            let copied=map.clone();
            assert_eq!(copied.len(),count);
            assert!(copied.allocated_bytes()<=allocated);
            let payload=count*std::mem::size_of::<(ui_contract::UiText,ui_contract::UiText)>();
            assert!(allocated>=payload);
            let node:TreeNode=ui_contract::tree_item(ui_contract::Label(text("Layer"))).drag_data(map).into();
            assert_eq!(census(&node)-baseline,allocated*SURFACE_RECONCILE_SEMANTIC_COPIES);
            if count==0 {assert_eq!(allocated,0);}
            if count==1 {assert!(allocated<32*std::mem::size_of::<(ui_contract::UiText,ui_contract::UiText)>());assert!(54*allocated*SURFACE_RECONCILE_SEMANTIC_COPIES<8*1024*1024);}
        }
    }
}
