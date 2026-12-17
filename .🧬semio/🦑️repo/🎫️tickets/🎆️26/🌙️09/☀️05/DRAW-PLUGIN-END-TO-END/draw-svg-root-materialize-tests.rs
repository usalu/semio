#[cfg(test)]
mod materialize_tests {
    use super::*;
    use crate::schema::snapshot::ViewBox;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    fn root() -> SvgNode { SvgNode::Element { name: "svg".into(), attrs: vec![
        SvgAttr { name: "viewBox".into(), value: SvgAttributeValue::ViewBox(ViewBox { min_x: 0.0, min_y: 0.0, width: 640.0, height: 480.0 }) },
        SvgAttr { name: "width".into(), value: SvgAttributeValue::Text("640".into()) },
        SvgAttr { name: "height".into(), value: SvgAttributeValue::Text("480".into()) },
    ], children: vec![SvgNode::Element { name: "title".into(), attrs: vec![], children: vec![SvgNode::Text { text: "  α".into() }, SvgNode::CData { text: " β ".into() }] }] } }
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 } }
    fn wallet() -> AuthoringWallet { AuthoringWallet::new(RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 }, 1 << 28) }
    fn probe(root: &SvgNode, wallet: &mut AuthoringWallet) -> SvgRootProbe {
        let mut probe = None; let t = wallet.run_invoked(grant(), 32768, |e| SvgRootProbe::begin(root, &mut probe, e)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
        loop { let t = wallet.run_invoked(grant(), 32768, |e| probe.as_mut().unwrap().advance(root, e)).unwrap().unwrap(); let (turn, receipt) = t.output.unwrap(); wallet.post(receipt).unwrap(); if turn == SvgRootProbeTurn::Complete { break; } }
        probe.unwrap()
    }
    #[test]
    fn viewport_and_title_preserve_owner_under_denial() {
        let root = root(); let mut w = wallet(); let probe = probe(&root, &mut w); let mut viewport = None;
        if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| probe.materialize_viewport(&root, &mut viewport, e)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); } assert!(viewport.is_none());
        let t = w.run_invoked(grant(), 32768, |e| probe.materialize_viewport(&root, &mut viewport, e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap();
        assert_eq!(viewport.unwrap(), SvgRootViewport { width: 640.0, height: 480.0, transform: [1.0,0.0,0.0,1.0,0.0,0.0], user_viewport: [640.0,480.0] });
        let mut title = None;
        if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| probe.begin_title(&root, &mut title, e)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); } assert!(title.is_none());
        let t = w.run_invoked(grant(), 32768, |e| probe.begin_title(&root, &mut title, e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap();
        loop { if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| title.as_mut().unwrap().advance(&root,e)).unwrap() { assert_eq!(t.output.unwrap().1, Default::default()); }
            let t = w.run_invoked(grant(), 32768, |e| title.as_mut().unwrap().advance(&root,e)).unwrap().unwrap(); let (done, receipt) = t.output.unwrap(); w.post(receipt).unwrap(); if done { break; } }
        let mut output = None;
        if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| SvgRootTitle::take(&mut title, &mut output,e)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); } assert!(title.is_some() && output.is_none());
        let t = w.run_invoked(grant(), 32768, |e| SvgRootTitle::take(&mut title, &mut output,e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap(); assert_eq!(output.as_deref(),Some("α β")); assert!(title.is_none());
    }
    #[test]
    fn partial_title_cancellation_retires_with_original_wallet() {
        let root = root(); let mut w = wallet(); let probe = probe(&root, &mut w); let mut title = None;
        let t = w.run_invoked(grant(), 32768, |e| probe.begin_title(&root, &mut title, e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap();
        let t = w.run_invoked(grant(), 32768, |e| title.as_mut().unwrap().advance(&root,e)).unwrap().unwrap(); w.post(t.output.unwrap().1).unwrap();
        let mut retirement = None;
        if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| SvgRootTitle::begin_retirement(&mut title,&mut retirement,e)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); } assert!(title.is_some() && retirement.is_none());
        let t = w.run_invoked(grant(), 32768, |e| SvgRootTitle::begin_retirement(&mut title,&mut retirement,e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap(); assert!(title.is_none());
        let mut retirement = retirement.unwrap();
        while !retirement.terminal_is_empty() { let d = retirement.next_demand(4096).unwrap(); let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }; let (t, _) = w.run_settled(g, 1 << 20, |e| retirement.step(4096,e)).unwrap().unwrap(); t.result.unwrap(); }
    }
    #[test]
    fn viewport_matches_live_draw_for_units_alignment_and_invalid_input() {
        for (width, height, aspect) in [("96px","2in","xMidYMid meet"),("12pt","3pc","xMaxYMin slice"),("100","40","none"),("-1","20","none"),("12","20","bad")] {
            let root = SvgNode::Element { name: "svg".into(), attrs: vec![
                SvgAttr { name: "viewBox".into(), value: SvgAttributeValue::ViewBox(ViewBox { min_x: 2.0, min_y: 4.0, width: 20.0, height: 10.0 }) },
                SvgAttr { name: "width".into(), value: SvgAttributeValue::Text(width.into()) }, SvgAttr { name: "height".into(), value: SvgAttributeValue::Text(height.into()) }, SvgAttr { name: "preserveAspectRatio".into(), value: SvgAttributeValue::Text(aspect.into()) }], children: vec![] };
            let SvgNode::Element { attrs, .. } = &root else { unreachable!() }; let expected = viewport(attrs);
            let mut w = wallet(); let probe = probe(&root, &mut w); let mut actual = None;
            let t = w.run_invoked(grant(), 32768, |e| probe.materialize_viewport(&root, &mut actual, e)).unwrap().unwrap();
            match (expected, t.output) { (Ok((width,height,transform)),Ok(receipt)) => { w.post(receipt).unwrap(); let actual=actual.unwrap(); assert_eq!((actual.width,actual.height,actual.transform),(width,height,transform)); }, (Err(_),Err(_)) => assert!(actual.is_none()), _ => panic!("viewport contract mismatch for {width} {height} {aspect}") }
        }
    }

    #[test]
    fn immutable_root_preparation_owns_borrow_until_metadata_complete() {
        let root = root(); let mut w = wallet(); let mut preparation = None;
        if let Some(t) = w.run_invoked(RetainedCloneGrant::default(), 32768, |e| SvgRootPreparation::begin(&root, &mut preparation, e)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); } assert!(preparation.is_none());
        let t = w.run_invoked(grant(), 32768, |e| SvgRootPreparation::begin(&root, &mut preparation, e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap();
        loop { let t=w.run_invoked(grant(),32768,|e| preparation.as_mut().unwrap().advance(e)).unwrap().unwrap(); let (turn,receipt)=t.output.unwrap(); w.post(receipt).unwrap(); if turn==SvgRootProbeTurn::Complete { break; } }
        let mut viewport=None; let t=w.run_invoked(grant(),32768,|e| preparation.as_ref().unwrap().materialize_viewport(&mut viewport,e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap(); assert_eq!(viewport.unwrap().width,640.0);
        let mut title=None; let t=w.run_invoked(grant(),32768,|e| preparation.as_ref().unwrap().begin_title(&mut title,e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap();
        loop {let t=w.run_invoked(grant(),32768,|e| preparation.as_ref().unwrap().advance_title(title.as_mut().unwrap(),e)).unwrap().unwrap(); let (done,receipt)=t.output.unwrap();w.post(receipt).unwrap();if done {break;}}
        let mut output=None; let t=w.run_invoked(grant(),32768,|e| SvgRootTitle::take(&mut title,&mut output,e)).unwrap().unwrap(); w.post(t.output.unwrap()).unwrap(); assert_eq!(output.as_deref(),Some("α β"));
        drop(preparation); let owned_root = root; assert!(matches!(owned_root,SvgNode::Element{..}));
    }

    #[test]
    fn live_draw_child_queue_preserves_order_and_retires_midway() {
        use crate::schema::snapshot::SvgRetireDeque;
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let source=(0..1024).map(|i| SvgNode::Text { text: i.to_string() }).collect::<Vec<_>>();
        let mut children=SvgRetireDeque(source.into());
        for i in 0..53 { let Some(SvgNode::Text { text })=children.0.pop_front() else { panic!("missing child") }; assert_eq!(text, i.to_string()); }
        assert_eq!(children.0.len(),971);
        let mut retirement=ControlledRetirement::retain(children); let mut w=wallet(); let mut turns=0;
        while !retirement.terminal_is_empty() { let d=retirement.next_demand(4096).unwrap(); let g=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:d.copy_bytes, maximum_capacity_bytes:d.capacity_bytes, maximum_release_bytes:d.release_bytes, maximum_depth:d.depth }; let (t,_)=w.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap(); t.result.unwrap(); turns+=1; assert!(turns<100000); }
        assert!(turns>971);
    }

    #[test]
    fn live_index_frame_retires_attributes_children_and_output() {
        use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
        let attrs=(0..1024).map(|i| SvgAttr {name:format!("a{i}"),value:SvgAttributeValue::Text("v".into())}).collect();
        let children=(0..1024).map(|i| SvgNode::Text{text:i.to_string()}).collect::<Vec<_>>();
        let output=vec![SvgNode::Text{text:"done".into()}];
        let frame=IndexWork::Children{name:"g".into(),attrs:SvgRetireVec(attrs),children:SvgRetireDeque(children.into()),output:SvgRetireVec(output)};
        assert!(frame.retirement_ready());let mut retirement=ControlledRetirement::retain(frame);let mut w=wallet();let mut turns=0;
        while !retirement.terminal_is_empty() {let d=retirement.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<100000);}
        assert!(turns>2048);
    }

    #[test]
    fn live_index_stack_retires_deep_and_wide_with_bounded_readiness() {
        use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
        let mut stack=DrawIndexStack(Vec::new());
        for i in 0..1024 {stack.push(IndexWork::Children{name:i.to_string(),attrs:SvgRetireVec(Vec::new()),children:SvgRetireDeque(Vec::new().into()),output:SvgRetireVec(Vec::new())});}
        assert!(stack.retirement_ready());let mut retirement=ControlledRetirement::retain(stack);let mut w=wallet();let mut turns=0;
        while !retirement.terminal_is_empty() {let d=retirement.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<100000);}
        assert!(turns>1024);
    }

    #[test]
    fn job_cancellation_retains_index_until_original_grant() {
        let mut job=SvgImportJob {index_pending:DrawIndexStack(vec![IndexWork::Node(root())]),pending:DrawWorkStack(Vec::new()),groups:DrawGroupStack(Vec::new()),gradients:BTreeMap::new(),document:None,cancelled:false,user_viewport:[0.0,0.0],indexed:0,completed:0,failed:false};let mut w=wallet();let mut retirement=None;
        let t=w.run_invoked(grant(),32768,|e|job.begin_index_retirement(&mut retirement,e)).unwrap().unwrap();assert!(t.output.is_err());assert_eq!(job.index_pending.len(),1);
        job.request_cancel();
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|job.begin_index_retirement(&mut retirement,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}assert_eq!(job.index_pending.len(),1);assert!(retirement.is_none());
        let t=w.run_invoked(grant(),32768,|e|job.begin_index_retirement(&mut retirement,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();assert!(job.index_pending.is_empty());
        let mut retirement=retirement.unwrap();while !retirement.terminal_is_empty(){let d=retirement.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
    }

    #[test]
    fn job_cancellation_retains_render_work_until_funded() {
        let pending=(0..1024).map(|i|Work::Element {node:SvgNode::Text{text:i.to_string()},style:Style::new(),id:i.to_string()}).collect();
        let mut job=SvgImportJob {index_pending:DrawIndexStack(Vec::new()),pending:DrawWorkStack(pending),groups:DrawGroupStack(Vec::new()),gradients:BTreeMap::new(),document:None,cancelled:false,user_viewport:[0.0,0.0],indexed:0,completed:0,failed:false};let mut w=wallet();let mut retirement=None;job.request_cancel();
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|job.begin_work_retirement(&mut retirement,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}assert_eq!(job.pending.len(),1024);assert!(retirement.is_none());
        let t=w.run_invoked(grant(),32768,|e|job.begin_work_retirement(&mut retirement,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();assert!(job.pending.is_empty());
        let mut retirement=retirement.unwrap();let mut turns=0;while !retirement.terminal_is_empty(){let d=retirement.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<100000);}assert!(turns>1024);
    }

    #[test]
    fn job_cancellation_transfers_remaining_owners_only_when_funded() {
        let gradients=(0..128).map(|i|(i.to_string(),SvgNode::Text{text:i.to_string()})).collect();
        let mut job=SvgImportJob {index_pending:DrawIndexStack(Vec::new()),pending:DrawWorkStack(Vec::new()),groups:DrawGroupStack((0..128).map(|i|DrawingGroupBody{name:i.to_string()}).collect()),gradients,document:Some(DrawingSnapshot{title:"title".into()}),cancelled:true,user_viewport:[0.0,0.0],indexed:0,completed:0,failed:false};let mut w=wallet();
        let mut g=None;let mut m=None;let mut d=None;
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|job.begin_group_retirement(&mut g,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|job.begin_gradient_retirement(&mut m,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|job.begin_document_retirement(&mut d,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}
        assert_eq!(job.groups.len(),128);assert_eq!(job.gradients.len(),128);assert!(job.document.is_some());
        let t=w.run_invoked(grant(),32768,|e|job.begin_group_retirement(&mut g,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();
        let t=w.run_invoked(grant(),32768,|e|job.begin_gradient_retirement(&mut m,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();
        let t=w.run_invoked(grant(),32768,|e|job.begin_document_retirement(&mut d,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();
        assert!(job.groups.is_empty()&&job.gradients.is_empty()&&job.document.is_none());
        macro_rules! drain {($owner:expr)=>{{let mut owner=$owner.unwrap();while !owner.terminal_is_empty(){let x=owner.next_demand(4096).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:x.copy_bytes,maximum_capacity_bytes:x.capacity_bytes,maximum_release_bytes:x.release_bytes,maximum_depth:x.depth};let (t,_)=w.run_settled(grant,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}}}}
        drain!(g);drain!(m);drain!(d);
    }

    #[test]
    fn physical_deque_release_quote_is_visible_for_large_single_backing() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let mut nodes=Vec::with_capacity(32768);nodes.push(SvgNode::Text{text:"x".into()});let bytes=nodes.capacity()*std::mem::size_of::<SvgNode>();assert!(bytes>1<<20);
        let mut owner=ControlledRetirement::retain(SvgRetireDeque(nodes.into()));let mut w=AuthoringWallet::new(RetainedCloneGrant {maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096},1<<28);let mut max_release=0usize;
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
        println!("deque allocated bytes={bytes} maximum release quote={max_release}");assert!(max_release>1<<20);
    }

    #[test]
    fn full_job_owner_retires_populated_collections_under_wallet() {
        use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
        let job=SvgImportJob {index_pending:DrawIndexStack(vec![IndexWork::Node(root())]),pending:DrawWorkStack(vec![Work::Element{node:root(),style:Style::new(),id:"svg".into()}]),groups:DrawGroupStack(vec![DrawingGroupBody{name:"g".into()}]),gradients: [("a".into(),root())].into_iter().collect(),document:Some(DrawingSnapshot{title:"title".into()}),cancelled:true,user_viewport:[0.0,0.0],indexed:0,completed:0,failed:false};
        assert!(job.retirement_ready());assert!(SvgImportJob::controlled_retirement_supported());let mut owner=ControlledRetirement::retain(job);let mut w=wallet();
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
    }

    #[test]
    fn paged_svg_nodes_retire_under_one_mebibyte_release_ceiling() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let mut nodes=semio_framework_value::PagedList::<SvgNode,{usize::MAX}>::new();for i in 0..32768 {nodes.push(SvgNode::Text{text:i.to_string()});}
        let mut owner=ControlledRetirement::retain(nodes);let mut w=wallet();let mut max_release=0usize;let mut turns=0;
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);assert!(d.release_bytes<=1<<20,"release quote {}",d.release_bytes);let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<1000000);}
        println!("paged nodes=32768 max release quote={max_release} turns={turns}");
    }

    #[test]
    fn original_wallet_builds_paged_svg_nodes_without_contiguous_backing() {
        use semio_framework_value::{PagedList,PagedListReservationOutcome};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let mut nodes=PagedList::<SvgNode,{usize::MAX}>::new();let mut w=AuthoringWallet::new(RetainedCloneGrant {maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<20,maximum_depth:4096},1<<30);
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};
        for _ in 0..32768 {while !nodes.has_reserved_slot(){
            if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|nodes.reserve_one_funded(e)).unwrap(){assert!(matches!(t.output.result.unwrap(),PagedListReservationOutcome::Denied));}
            let t=w.run_invoked(grant,32768,|e|nodes.reserve_one_funded(e)).unwrap().unwrap();match t.output.result.unwrap(){PagedListReservationOutcome::Ready(receipt)=>w.post(receipt).unwrap(),PagedListReservationOutcome::Denied=>panic!("funded reserve denied")};
        } let mut value=Some(SvgNode::Text{text:String::new()});
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|nodes.push_reserved_effect(&mut value,e)).unwrap(){assert_eq!(t.output.result.unwrap().progress(),Default::default());}assert!(value.is_some());
        let t=w.run_invoked(grant,32768,|e|nodes.push_reserved_effect(&mut value,e)).unwrap().unwrap();w.post(t.output.result.unwrap().progress()).unwrap();assert!(value.is_none());}
        assert_eq!(nodes.len(),32768);let mut owner=ControlledRetirement::retain(nodes);let mut max_release=0;
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
        println!("funded paged nodes=32768 maximum release={max_release}");
    }

    #[test]
    fn original_wallet_builds_and_consumes_paged_draw_frames() {
        use semio_framework_value::PagedListReservationOutcome;
        let mut frames=DrawPagedIndex::default();let mut w=AuthoringWallet::new(RetainedCloneGrant {maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<20,maximum_depth:4096},1<<30);
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};
        for _ in 0..32768 {while !frames.0.has_reserved_slot(){let t=w.run_invoked(grant,32768,|e|frames.0.reserve_one_funded(e)).unwrap().unwrap();match t.output.result.unwrap(){PagedListReservationOutcome::Ready(receipt)=>w.post(receipt).unwrap(),PagedListReservationOutcome::Denied=>panic!("reserve denied")};}
            let mut item=Some(IndexWork::Node(SvgNode::Text{text:String::new()}));let t=w.run_invoked(grant,32768,|e|frames.0.push_reserved_effect(&mut item,e)).unwrap().unwrap();w.post(t.output.result.unwrap().progress()).unwrap();assert!(item.is_none());}
        let mut item=None;if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|frames.0.pop_source_step(&mut item,e)).unwrap(){assert_eq!(t.output.result.unwrap().progress(),Default::default());}assert!(item.is_none());assert_eq!(frames.0.len(),32768);
        let t=w.run_invoked(grant,32768,|e|frames.0.pop_source_step(&mut item,e)).unwrap().unwrap();w.post(t.output.result.unwrap().progress()).unwrap();assert!(item.is_some());assert_eq!(frames.0.len(),32767);drop(item);
        let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(frames);let mut max_release=0;
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);assert!(d.release_bytes<=1<<20);let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
        println!("funded paged index frames=32768 maximum release={max_release}");
    }

    #[test]
    fn original_root_moves_into_paged_index_only_after_each_grant() {
        use semio_framework_value::PagedListReservationOutcome;
        let mut root=Some(root());let mut builder=None;let mut w=wallet();
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|DrawFundedIndexStart::begin(&mut root,&mut builder,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}assert!(root.is_some()&&builder.is_none());
        let t=w.run_invoked(grant(),32768,|e|DrawFundedIndexStart::begin(&mut root,&mut builder,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();assert!(root.is_none());
        while !builder.as_ref().unwrap().index.0.has_reserved_slot(){let t=w.run_invoked(grant(),32768,|e|builder.as_mut().unwrap().reserve(e)).unwrap().unwrap();match t.output.result.unwrap(){PagedListReservationOutcome::Ready(receipt)=>w.post(receipt).unwrap(),PagedListReservationOutcome::Denied=>panic!("reserve denied")};}
        if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|builder.as_mut().unwrap().append(e)).unwrap(){assert_eq!(t.output.result.unwrap().progress(),Default::default());}assert!(builder.as_ref().unwrap().pending.is_some());
        let t=w.run_invoked(grant(),32768,|e|builder.as_mut().unwrap().append(e)).unwrap().unwrap();w.post(t.output.result.unwrap().progress()).unwrap();
        let mut index=None;if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|DrawFundedIndexStart::finish(&mut builder,&mut index,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}assert!(builder.is_some()&&index.is_none());
        let t=w.run_invoked(grant(),32768,|e|DrawFundedIndexStart::finish(&mut builder,&mut index,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();assert!(builder.is_none());let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(index.unwrap());
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
    }

    #[test]
    fn original_bound_root_retains_oversized_child_backing_at_limit() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let mut children=Vec::with_capacity(32768);children.push(SvgNode::Text{text:String::new()});let bytes=children.capacity()*std::mem::size_of::<SvgNode>();
        let root=SvgNode::Element{name:"svg".into(),attrs:Vec::new(),children};let mut owner=ControlledRetirement::retain(root);let mut w=wallet();let blocked;
        loop {let d=owner.next_demand(4096).unwrap();if d.release_bytes>1<<20 {blocked=d.release_bytes;break;}let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();assert!(!owner.terminal_is_empty());}
        assert_eq!(blocked,bytes);assert!(!owner.terminal_is_empty());println!("bound root single release quote={blocked}");
        let mut cleanup=AuthoringWallet::new(RetainedCloneGrant {maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096},1<<28);
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=cleanup.run_settled(g,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
    }

    #[test]
    fn original_wallet_produces_and_consumes_ordered_paged_node_queue() {
        use semio_framework_value::PagedListReservationOutcome;
        let mut queue=DrawPagedNodeQueue::default();let mut w=AuthoringWallet::new(RetainedCloneGrant {maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<20,maximum_depth:4096},1<<30);
        let g=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64};
        for i in 0..32768 {while !queue.items.has_reserved_slot(){let t=w.run_invoked(g,32768,|e|queue.reserve(e)).unwrap().unwrap();match t.output.result.unwrap(){PagedListReservationOutcome::Ready(receipt)=>w.post(receipt).unwrap(),PagedListReservationOutcome::Denied=>panic!("reserve denied")};}let mut item=Some(Some(SvgNode::Text{text:i.to_string()}));let t=w.run_invoked(g,32768,|e|queue.append(&mut item,e)).unwrap().unwrap();w.post(t.output.result.unwrap().progress()).unwrap();assert!(item.is_none());}
        for i in 0..53 {let mut out=None;if let Some(t)=w.run_invoked(RetainedCloneGrant::default(),32768,|e|queue.next(&mut out,e)).unwrap(){assert_eq!(t.output.unwrap(),Default::default());}assert!(out.is_none());let t=w.run_invoked(g,32768,|e|queue.next(&mut out,e)).unwrap().unwrap();w.post(t.output.unwrap()).unwrap();let Some(SvgNode::Text{text})=out else{panic!("missing node")};assert_eq!(text,i.to_string());}
        let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(queue);let mut max_release=0;
        while !owner.terminal_is_empty(){let d=owner.next_demand(4096).unwrap();max_release=max_release.max(d.release_bytes);assert!(d.release_bytes<=1<<20);let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=w.run_settled(grant,1<<20,|e|owner.step(4096,e)).unwrap().unwrap();t.result.unwrap();}
        println!("funded ordered queue=32768 maximum release={max_release}");
    }

}
