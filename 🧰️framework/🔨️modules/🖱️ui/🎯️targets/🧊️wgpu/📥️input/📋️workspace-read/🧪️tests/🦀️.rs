//! 🧪️ Source-owned workspace clipboard recipient cases.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }

#[test]
fn workspace_results_are_exact_and_source_bound() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.bind_source_epoch(1);
    let mut input = InputState::<()>::default();
    assert!(caller.turn(grant(), |cx| input.bind_original_clipboard_dispatch(cx, 1)).unwrap());
    let mut previous = None;
    for row in rows.as_array().unwrap() {
        let token = caller.turn(grant(), |cx| input.begin_workspace_clipboard_read(cx)).unwrap().unwrap();
        if let Some(old) = previous { assert_ne!(old, token); assert!(caller.turn(grant(), |cx| input.take_workspace_clipboard_result(old, cx)).is_err()); }
        assert!(!caller.turn(grant(), |cx| input.close_workspace_clipboard_read(token, cx)).unwrap());
        assert!(caller.turn(grant(), |cx| input.take_workspace_clipboard_result(token, cx)).unwrap().is_none());
        let expected = match row["kind"].as_str().unwrap() { "absent" => Ok(None), "text" => Ok(Some(row["text"].as_str().unwrap().to_owned())), _ => Err(BoundedActionFault::Structure) };
        let pointer = expected.as_ref().ok().and_then(|v|v.as_ref()).map(|s|s.as_ptr());
        let comparison = expected.clone();
        assert!(input.record_workspace_clipboard_result(token, expected).is_ok());
        let result = caller.turn(grant(), |cx| input.take_workspace_clipboard_result(token, cx)).unwrap().unwrap();
        assert_eq!(result, comparison);
        assert_eq!(pointer, result.as_ref().ok().and_then(|v|v.as_ref()).map(|s|s.as_ptr()));
        assert!(caller.turn(grant(), |cx| input.take_workspace_clipboard_result(token, cx)).is_err());
        assert!(caller.turn(grant(), |cx| input.close_workspace_clipboard_read(token, cx)).unwrap());
        input.original_clipboard_intents.iter_mut().find(|x|x.is_some()).unwrap().take();
        previous = Some(token);
    }
    caller.retire(grant());
}
