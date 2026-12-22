//! 🧪️ Exact-request export asset delivery and cancellation across slot reuse.
use super::*;

pub fn retire(token: WorldAssetRequestToken) {
    let mut authority = crate::renderer_asset_io().lock().unwrap();
    authority.cancel_request(token);
    for _ in 0..4096 {
        if !authority.retire_cancelled_step() { break; }
    }
}

#[test]
fn icon_export_asset_fault_is_delivered_once_to_its_exact_request() {
    let mut first = IconExportAssetRequest::new("/mesh/export-first.glb").unwrap();
    let mut sibling = IconExportAssetRequest::new("/mesh/export-first.glb").unwrap();
    let first_token = first.token.unwrap();
    let sibling_token = sibling.token.unwrap();
    assert_ne!(first_token, sibling_token);
    assert!(first_token.revision > 0 && first_token.revision < u64::MAX);
    assert_eq!(first_token.revision, first_token.generation);
    assert_eq!(sibling_token.revision, sibling_token.generation);
    assert_ne!(first_token.revision, sibling_token.revision);
    reject(first_token, IconExportAssetFault::Transport { retryable: true });
    assert!(first.take_ready().unwrap().unwrap_err().is_retryable());
    assert!(first.take_ready().is_none());
    assert!(sibling.take_ready().is_none());
    retire(first_token);
    let mut replacement = IconExportAssetRequest::new("/mesh/export-replacement.glb").unwrap();
    let replacement_token = replacement.token.unwrap();
    assert_ne!(first_token, replacement_token);
    reject(first_token, IconExportAssetFault::Transport { retryable: true });
    assert!(replacement.take_ready().is_none());
    assert!(sibling.take_ready().is_none());
    reject(sibling_token, IconExportAssetFault::Rejected("invalid GLB".into()));
    let fault = sibling.take_ready().unwrap().unwrap_err();
    assert!(!fault.is_retryable());
    assert_eq!(fault.to_string(), "invalid GLB");
    while !replacement.close_step() {}
    retire(sibling_token);
    retire(replacement_token);
    assert!(slots().lock().unwrap().iter().all(Option::is_none));
}

#[test]
fn icon_export_asset_abandoned_request_is_cancelled_and_retired() {
    let first = IconExportAssetRequest::new("/mesh/export-abandoned.glb").unwrap();
    let token = first.token.unwrap();
    let mut sibling = IconExportAssetRequest::new("/mesh/export-still-live.glb").unwrap();
    let sibling_token = sibling.token.unwrap();
    drop(first);
    assert!(crate::renderer_asset_io().lock().unwrap().cancellation_requested(token));
    assert!(!crate::renderer_asset_io().lock().unwrap().cancellation_requested(sibling_token));
    while retire_cancelled_step() {}
    assert!(sibling.take_ready().is_none());
    while !sibling.close_step() {}
    retire(token);
    retire(sibling_token);
    assert!(slots().lock().unwrap().iter().all(Option::is_none));
}

