//! 🧪️ Retained context discovery keeps every prefix source-bound and allocation-free.
use semio_framework::ViewModel;
use semio_plugin_plugin_program::surface_context::{SurfaceContexts,SurfaceWindowLeaseCursor};
/// 🗑️ Retires one owner through the original effect bank, because dropping an unretired owner abandons its ordered-map roots.
fn drain<T:semio_framework_value::retirement::RetireOwned>(value:T){
    use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};
    let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1<<10};
    let mut bank=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::Wallet::new(stock,1<<30));
    let mut owner=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("controlled custody"));
    let body=1<<24;
    for _ in 0..1<<20{
        if owner.terminal_is_empty(){return}
        let work=owner.next_computational_work(body).expect("retirement work");let d=owner.next_demand(body).expect("retirement demand");
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
        let(poll,_)=semio_framework_value_testing_admission::driven::<semio_framework_value::OriginalRetirementFailure>(&mut bank,grant,work.max(1),|effect,reply,recover|if recover{owner.recover_step_into(body,effect,reply)}else{owner.step_into(body,effect,reply)});
        bank.take_admitted();
        match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>{turn.result.expect("retirement step succeeds");}semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("retirement step stayed pending")}
    }
    panic!("retirement reaches its terminal within the bound");
}
#[test]
fn auxiliary_context_capture_is_incremental_and_refuses_substituted_sources_at_each_prefix(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🪟️surface-context-lifecycle/🔣️.json")).unwrap();
    let policy:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/context-cursor.json")).unwrap();
    let mut view:ViewModel=serde_json::from_value(fixture["view"].clone()).unwrap();let window="left";let locale=view.locale;
    for row in policy["invalidations"].as_array().unwrap(){for prefix in policy["mutationPrefixes"].as_array().unwrap(){
        let mut contexts=SurfaceContexts::default();contexts.insert("7:left".into(),"graph".into(),view.for_window_instance(window).unwrap()).unwrap();
        let mut substitute=SurfaceContexts::default();substitute.insert("7:left".into(),"graph".into(),view.for_window_instance(window).unwrap()).unwrap();
        let mut cursor=SurfaceWindowLeaseCursor::default();
        for _ in 0..prefix.as_u64().unwrap(){let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.step(&contexts,window,locale));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));if result.unwrap().is_some(){break}}
        let result=match row.as_str().unwrap(){
            "source-update"=>{contexts.update_view(&view);cursor.step(&contexts,window,locale)},
            "target-substitution"=>cursor.step(&contexts,"right",locale),
            "context-substitution"=>cursor.step(&substitute,window,locale),
            _=>unreachable!(),
        };
        assert!(result.is_err());assert!(cursor.step(&contexts,window,locale).is_err());
        drain(contexts);drain(substitute);
    }}
    let mut contexts=SurfaceContexts::default();contexts.insert("7:left".into(),"graph".into(),view.for_window_instance(window).unwrap()).unwrap();let mut cursor=SurfaceWindowLeaseCursor::default();let mut lease=None;
    for turn in 0..policy["maximumTurns"].as_u64().unwrap(){
        let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.step(&contexts,window,locale));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));lease=result.unwrap();if lease.is_some(){assert!(turn>=semio_ui_contract::UI_RESIDENT_SLOTS as u64);break;}
    }
    let lease=lease.unwrap();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||contexts.borrow_window_lease(lease).is_some());assert!(result);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    drain(contexts);std::mem::take(&mut view.active_utility_by_window_id).retire_cold();std::mem::take(&mut view.tool_run_trace_cursor_by_window_id).retire_cold();
}

