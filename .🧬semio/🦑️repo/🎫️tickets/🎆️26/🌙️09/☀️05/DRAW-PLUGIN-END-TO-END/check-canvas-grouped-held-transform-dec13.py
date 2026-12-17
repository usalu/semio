"""🔧 Wire the actual grouped fixture to its own Source hold."""

def retirement_fixture(ticket):
    original=(ticket/'check-canvas-grouped-original-fixture-dec13.rs').read_text()
    start=original.index('fn fixture_retire_painter(')
    stop=original.index('fn fixture_retire_handoff_port(',start)
    return original[:start]+(ticket/'check-canvas-grouped-held-fixture-dec13.rs').read_text()+original[stop:]

def fund_fixture(tests):
    begin=tests.index('fn mounted_producer_moves_captured_viewer_data_into_frame_ports(')
    anchor='    let mut job=caller();'
    index=tests.index(anchor,begin)+len(anchor)
    provision='''
    let mut producing_funding=None;
    let floor=RetainedCloneGrant { maximum_items:16384,maximum_copy_bytes:4<<20,
        maximum_release_bytes:16<<20,maximum_depth:128,..Default::default() };
    for _ in 0..32 {
        if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(&mut producing_funding,floor,1<<19)).unwrap(){break}
    }
    assert!(producing_funding.is_some());
'''
    if '--diagnose' in __import__('sys').argv:
        provision+='    let mut phase_costs=std::collections::BTreeMap::<&str,(usize,usize)>::new();\n'
        start=tests.index('        let begin=std::time::Instant::now();',begin)
        tests=tests[:start]+'''        let phase=producer.fixture_phase_name();
        let copy_before=job.cumulative_receipt().copied_bytes;
'''+tests[start:]
        finish=tests.index('        elapsed.push(begin.elapsed().as_micros());',start)
        tests=tests[:finish]+'''        let phase_cost=phase_costs.entry(phase).or_default();
        phase_cost.0+=1;
        phase_cost.1+=job.cumulative_receipt().copied_bytes-copy_before;
'''+tests[finish:]
        report=tests.index('    elapsed.sort_unstable();',finish)
        tests=tests[:report]+'''    println!("Mounted build paid phase costs {:?}",phase_costs);
    let child_costs=crate::FIXTURE_DECODE_CHILD.with(|cell|cell.get());
    println!("Mounted decode completed layer actions {}, layer copy {}, raster actions {}, raster copy {}",
        child_costs.0,child_costs.1,child_costs.2,child_costs.3);
'''+tests[report:]
    tests=tests[:index]+provision+tests[index:]
    old='fixture_retire_painter(&mut job,painter,&mut output.camera);'
    assert tests.count(old)==1
    return tests.replace(old,'fixture_retire_painter(&mut job,painter,&mut output.camera,&mut producing_funding);',1)


def diagnose_decode(body):
    if '--diagnose' not in __import__('sys').argv:
        return body
    start=body.index('mod native_drive {')
    layer='&mut |_,spent| {'
    raster='NativeReceivingEffectPoll::Complete(outcome)=>advanced|=outcome.work!=0,'
    assert body.count(layer,start)==1 and body.count(raster,start)==1
    body=body[:start]+body[start:].replace(layer,'''&mut |step,spent| {
                    crate::FIXTURE_DECODE_CHILD.with(|cell|{
                        let (layers,copy,rasters,raster_copy)=cell.get();
                        cell.set((layers+1,copy+step.progress().copied_bytes,rasters,raster_copy));
                    });''',1)
    body=body[:start]+body[start:].replace(raster,'''NativeReceivingEffectPoll::Complete(outcome)=>{
                        if let Ok(step)=&outcome.result {
                            crate::FIXTURE_DECODE_CHILD.with(|cell|{
                                let (layers,copy,rasters,raster_copy)=cell.get();
                                cell.set((layers,copy,rasters+1,raster_copy+step.progress().copied_bytes));
                            });
                        }
                        advanced|=outcome.work!=0;
                    },''',1)
    return body+'''
thread_local! {
    static FIXTURE_DECODE_CHILD:std::cell::Cell<(usize,usize,usize,usize)>=const {std::cell::Cell::new((0,0,0,0))};
}
'''
