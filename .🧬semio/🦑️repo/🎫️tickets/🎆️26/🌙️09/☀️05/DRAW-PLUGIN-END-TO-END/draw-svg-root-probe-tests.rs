#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::snapshot::{SvgAttr, SvgAttributeValue};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    fn element(name: &str, attrs: Vec<SvgAttr>, children: Vec<SvgNode>) -> SvgNode {
        SvgNode::Element { name: name.into(), attrs, children }
    }
    fn text(value: &str) -> SvgNode { SvgNode::Text { text: value.into() } }

    #[test]
    fn original_wallet_probes_long_root_without_moving_it() {
        let mut attrs = vec![
            SvgAttr { name: "width".into(), value: SvgAttributeValue::Text("640".into()) },
            SvgAttr { name: "viewBox".into(), value: SvgAttributeValue::Text("0 0 640 480".into()) },
            SvgAttr { name: "height".into(), value: SvgAttributeValue::Text("480".into()) },
            SvgAttr { name: "preserveAspectRatio".into(), value: SvgAttributeValue::Text("xMidYMid meet".into()) },
        ];
        for i in 0..__EXTRA__ { attrs.push(SvgAttr { name: format!("data-{i}"), value: SvgAttributeValue::Text(String::new()) }); }
        let root = element("svg", attrs, vec![element("g", vec![], vec![]), element("title", vec![], vec![text("  α"), SvgNode::CData { text: " β ".into() }]), element("title", vec![], vec![text("ignored")])]);
        let other = element("svg", vec![], vec![]);
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        let mut probe = None;
        if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| SvgRootProbe::begin(&root, &mut probe, effect)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); }
        assert!(probe.is_none());
        let t = wallet.run_invoked(grant, 32768, |effect| SvgRootProbe::begin(&root, &mut probe, effect)).unwrap().unwrap();
        wallet.post(t.output.unwrap()).unwrap();
        let other_turn = wallet.run_invoked(grant, 32768, |effect| probe.as_mut().unwrap().advance(&other, effect)).unwrap().unwrap();
        assert!(other_turn.output.is_err());
        let mut turns = 0;
        loop {
            if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| probe.as_mut().unwrap().advance(&root, effect)).unwrap() {
                let (turn, receipt) = t.output.unwrap(); assert_eq!(turn, SvgRootProbeTurn::Denied); assert_eq!(receipt, Default::default());
            }
            assert!(probe.as_ref().unwrap().result().is_none());
            let t = wallet.run_invoked(grant, 32768, |effect| probe.as_mut().unwrap().advance(&root, effect)).unwrap().unwrap();
            let (turn, receipt) = t.output.unwrap(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
            turns += 1;
            if turn == SvgRootProbeTurn::Complete { break; }
            assert!(turns < 100000);
        }
        let result = probe.as_ref().unwrap().result().unwrap();
        assert_eq!(result, SvgRootProbeResult { viewbox: Some(__VIEWBOX__), width: Some(__WIDTH__), height: Some(__HEIGHT__), aspect: Some(__ASPECT__), title_child: Some(__TITLE_CHILD__), title_start: __TITLE_START__, title_end: __TITLE_END__, default_title: false });
        assert!(turns > __EXTRA__);
        let SvgNode::Element { attrs, children, .. } = &root else { panic!("root changed") };
        assert_eq!(attrs.len(), __EXTRA__ + 4); assert_eq!(children.len(), 3);
    }

    #[test]
    fn first_empty_title_remains_default_even_when_a_later_title_has_text() {
        let root = element("svg", vec![], vec![element("title", vec![], vec![text("  ")]), element("title", vec![], vec![text("ignored")])]);
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        let mut probe = None;
        let t = wallet.run_invoked(grant, 32768, |effect| SvgRootProbe::begin(&root, &mut probe, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
        loop {
            let t = wallet.run_invoked(grant, 32768, |effect| probe.as_mut().unwrap().advance(&root, effect)).unwrap().unwrap();
            let (turn, receipt) = t.output.unwrap(); wallet.post(receipt).unwrap();
            if turn == SvgRootProbeTurn::Complete { break; }
        }
        let result = probe.unwrap().result().unwrap();
        assert_eq!(result.title_child, Some(0)); assert!(result.default_title); assert_eq!((result.title_start, result.title_end), (0, 0));
    }

    #[test]
    fn draw_import_probe_refuses_empty_id_and_keeps_caller_root() {
        let root = Some(element("svg", vec![], vec![]));
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut wallet = AuthoringWallet::new(stock, 32768);
        let mut probe = None;
        let t = wallet.run_invoked(grant, 32768, |effect| SvgImportJob::begin_root_probe(&root, "", &mut probe, effect)).unwrap().unwrap();
        assert!(t.output.is_err()); assert!(probe.is_none() && root.is_some());
        if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| SvgImportJob::begin_root_probe(&root, "drawing", &mut probe, effect)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); }
        assert!(probe.is_none() && root.is_some());
        let t = wallet.run_invoked(grant, 32768, |effect| SvgImportJob::begin_root_probe(&root, "drawing", &mut probe, effect)).unwrap().unwrap();
        wallet.post(t.output.unwrap()).unwrap(); assert!(probe.is_some() && root.is_some());
    }
}
