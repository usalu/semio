//! 🧪️ Uses an actual native frame caller for physical read and paid closure.
use super::native_caller::range_pump::{NativeRangeFrameFault, NativeRangeFramePump, NativeRangeFrameStep};
use super::native_caller::{NativeFrameCaller, NativeFrameRootPolicyV1};
use semio_framework_blob_folder::{BlobAddress, BlobError, BlobFolder, ExactBlobFile};
use semio_framework_job::{Generation, OperationId};
use semio_framework_value::RetainedCloneStep;
use semio_renderer_wgpu_native_archive::range_read_job::{NativeRangeReadRequest, NativeRangeReadSources};
use std::cell::RefCell;

struct Folder(std::path::PathBuf);
impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

struct Scope<'a> {
    folders: [BlobFolder; 2],
    opened: &'a RefCell<Vec<usize>>,
}

impl NativeRangeReadSources for Scope<'_> {
    fn source_count(&self) -> usize { self.folders.len() }
    fn open_exact_source(&self, index: usize, hash: &BlobAddress, extent: usize) -> Result<Option<ExactBlobFile>, BlobError> {
        self.opened.borrow_mut().push(index);
        self.folders[index].open_exact(hash, extent)
    }
}

fn admitted_frame() -> NativeFrameCaller {
    let mut caller = NativeFrameCaller::new(OperationId(2021), Generation(1), super::clock, NativeFrameRootPolicyV1::initiating_event()).unwrap();
    for _ in 0..8 {
        if caller.ready() { break; }
        assert!(caller.admit_step().unwrap().result.is_ok());
    }
    assert!(caller.ready());
    caller
}

fn close_frame(caller: &mut NativeFrameCaller) {
    for _ in 0..32 {
        if matches!(caller.close_step().unwrap().result, Ok(RetainedCloneStep::Complete(_))) { break; }
    }
    assert!(caller.terminal_is_empty());
}

#[test]
fn the_worker_yields_each_callback_and_closes_without_substituting_a_caller() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️range-pump.json")).unwrap();
    let size = fixture["fileLength"].as_u64().unwrap() as usize;
    let offset = fixture["offset"].as_u64().unwrap();
    let length = fixture["length"].as_u64().unwrap() as u32;
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let name = format!("semio-range-frame-{}", std::process::id());
    let folder = Folder(root.join(name));
    let folders = [BlobFolder::at(folder.0.join("missing")), BlobFolder::at(folder.0.join("exact"))];
    let hash = folders[1].write_content(&vec![19; size]).unwrap();
    let url = format!("semio-blob:{hash}:{size}b");
    let request = NativeRangeReadRequest::from_url(&url, offset, length).unwrap();
    assert!(NativeRangeReadRequest::from_url(&url, offset, 0).is_none());
    assert!(NativeRangeReadRequest::from_url(&url, u64::MAX, length).is_none());
    assert!(NativeRangeReadRequest::from_url(&url, size as u64, length).is_none());
    let opened = RefCell::new(Vec::new());
    let mut caller = admitted_frame();
    let mut foreign = admitted_frame();
    let mut pump = NativeRangeFramePump::new(&caller, request, Scope { folders, opened: &opened }).unwrap();
    assert!(matches!(pump.step(&mut foreign, || true), Err(NativeRangeFrameFault::Context(_))));
    assert!(opened.borrow().is_empty());
    assert!(pump.completed_body().is_none());

    for _ in 0..96 {
        let before = opened.borrow().len();
        let step = pump.step(&mut caller, || true).unwrap();
        assert!(opened.borrow().len() <= before + 1);
        if step == NativeRangeFrameStep::Ready { break; }
        assert_eq!(step, NativeRangeFrameStep::Advanced);
    }
    let indices: Vec<_> = fixture["opened"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect();
    assert_eq!(*opened.borrow(), indices);
    assert!(pump.completed_body().unwrap().matches_url(&url, offset, offset + u64::from(length)));
    let fuel = caller.fuel_remaining();
    assert_eq!(pump.step(&mut caller, || true).unwrap(), NativeRangeFrameStep::Ready);
    assert_eq!(caller.fuel_remaining(), fuel);

    assert_eq!(pump.step(&mut caller, || false).unwrap(), NativeRangeFrameStep::Cancelled);
    assert!(pump.completed_body().is_none());
    let mut closed = false;
    for _ in 0..64 {
        let step = pump.step(&mut caller, || true).unwrap();
        if step == NativeRangeFrameStep::Closed { closed = true; break; }
        assert_eq!(step, NativeRangeFrameStep::Advanced);
    }
    assert!(closed && caller.original_loans_are_returned());
    close_frame(&mut caller);
    close_frame(&mut foreign);
}
