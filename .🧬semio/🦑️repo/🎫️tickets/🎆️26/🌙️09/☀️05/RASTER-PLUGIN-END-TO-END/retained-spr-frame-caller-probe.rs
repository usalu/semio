//! 📚️ Drives the actual SPR page reader with the offline verifier's fixture encoding.
extern crate self as protocol;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_decoding_loan;
extern crate self as semio_framework_value_native_owned;

pub mod format { pub mod retained { pub use crate::retained::*; } }
pub mod retained_clone { pub type NativeAllocationIdentity = usize; }
pub mod codec {
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct OriginalWireSourceIdentity { pub range_start: usize, pub address: usize, pub extent: usize, pub authority: Option<(u64, u64)> }
    pub trait RetainedWireByteSource {
        fn original_source_identity(&self) -> OriginalWireSourceIdentity;
        fn byte_at(&self, index: usize) -> Option<u8>;
        fn contiguous_prefix(&self, start: usize, maximum: usize) -> Option<&[u8]>;
    }
    #[derive(Clone, Copy)]
    pub struct HistoryReadLimits { pub file_bytes: u32, pub frame_body_bytes: u32, pub records: u32 }
    impl HistoryReadLimits { pub fn validate(&self) -> Result<(), crate::ValueError> { Ok(()) } }
}
pub enum ValueRefusalKind { InvalidValue }
#[derive(Debug)]
pub struct ValueError(&'static str, pub RetainedCloneProgress);
impl ValueError {
    pub fn literal(_: ValueRefusalKind, message: &'static str) -> Self { Self(message, Default::default()) }
    pub fn with_retained_progress(self, progress: RetainedCloneProgress) -> Self { Self(self.0, progress) }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize, pub maximum_depth: usize, pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize, pub maximum_release_bytes: usize,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize }
impl RetainedCloneProgress {
    pub fn fits(self, grant: RetainedCloneGrant) -> bool {
        self.copied_items <= grant.maximum_items && self.copied_bytes <= grant.maximum_copy_bytes
    }
}
#[derive(Clone, Copy, Default)]
pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
pub trait NativeDecodeCloseControl {
    fn ledger_identity(&self) -> usize;
    fn retirement_recipient_identity(&self) -> Option<u64>;
}
pub mod native_decoding {
    pub struct NativeDecodeControl<'a>(pub &'a bool);
    impl crate::NativeDecodeCloseControl for NativeDecodeControl<'_> {
        fn ledger_identity(&self) -> usize { self.0 as *const bool as usize }
        fn retirement_recipient_identity(&self) -> Option<u64> { Some(7) }
    }
    impl NativeDecodeControl<'_> {
        pub fn checkpoint(&self) -> Result<(), crate::ValueError> {
            if *self.0 { Ok(()) } else { Err(crate::ValueError::literal(crate::ValueRefusalKind::InvalidValue, "checkpoint refused")) }
        }
    }
}
struct Pages<'a> {
    bytes: &'a [u8],
    page: usize,
    borrow: bool,
    runs: std::cell::Cell<usize>,
}
impl codec::RetainedWireByteSource for Pages<'_> {
    fn original_source_identity(&self) -> codec::OriginalWireSourceIdentity {
        codec::OriginalWireSourceIdentity { range_start: 0, address: self.bytes.as_ptr() as usize, extent: self.bytes.len(), authority: Some((1, 2)) }
    }
    fn byte_at(&self, index: usize) -> Option<u8> { self.bytes.get(index).copied() }
    fn contiguous_prefix(&self, start: usize, maximum: usize) -> Option<&[u8]> {
        if !self.borrow { return None; }
        let count = maximum.min(self.page - start % self.page).min(self.bytes.len() - start);
        self.runs.set(self.runs.get() + count);
        self.bytes.get(start..start + count)
    }
}
fn run_frames(bytes: &[u8], page: usize, maximum: usize, borrow: bool, corrupt: bool) -> (usize, Vec<RetainedCloneProgress>) {
    use frames::{RetainedHistorySourceFrames, RetainedHistorySourceFramesStep};
    let allowed = true;
    let mut control = native_decoding::NativeDecodeControl(&allowed);
    let source = Pages { bytes, page, borrow, runs: std::cell::Cell::new(0) };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_depth: 64, maximum_copy_bytes: maximum, ..Default::default() };
    let range = (1, bytes.len() - 1);
    let limits = codec::HistoryReadLimits { file_bytes: 262_144, frame_body_bytes: 262_144, records: 32 };
    let mut owner = RetainedHistorySourceFrames::admit(&source, range, limits, &control, grant).unwrap().unwrap();
    owner.take_receipt().unwrap();
    let mut ledger = Vec::new();
    let mut rejected = false;
    while !owner.verified() {
        let step = owner.step(&source, &mut control, grant);
        let receipt = owner.take_receipt().unwrap();
        assert_eq!(receipt.0, grant);
        assert!(receipt.1.fits(grant));
        ledger.push(receipt.1);
        match step {
            Ok(RetainedHistorySourceFramesStep::Progress) => (),
            Err(error) => {
                assert_eq!(error.1, receipt.1);
                rejected = true;
                break;
            }
            other => panic!("unexpected verification step: {other:?}"),
        }
    }
    assert_eq!(rejected, corrupt);
    let position = owner.consumed_end();
    assert_eq!(position, if corrupt { range.1 - 1 } else { range.0 + 32 });
    if !corrupt {
        assert_eq!(owner.committed_sequence(), 1);
        for expected_kind in [64, REC_COMMIT] {
            assert_eq!(owner.step(&source, &mut control, grant).unwrap(), RetainedHistorySourceFramesStep::Frame);
            owner.take_receipt().unwrap();
            let mut frame = None;
            assert!(owner.take_frame_into(&source, &control, &mut frame, grant).unwrap());
            assert_eq!(frame.unwrap().kind(), expected_kind);
            owner.take_receipt().unwrap();
        }
        assert!(owner.is_ready());
    }
    assert_eq!(source.runs.get(), if borrow { range.1 - range.0 } else { 0 });
    owner.cancel();
    assert_eq!(owner.close_step(&source, &control, grant).unwrap(), RetainedHistorySourceFramesStep::Closed);
    owner.take_receipt().unwrap();
    assert!(owner.terminal_is_empty());
    (position, ledger)
}
fn main() {
    let mut checks = 0;
    for length in [0, 257, 65_537] {
        let (body, _) = encoded(length);
        let mut bytes = vec![0xaa];
        bytes.extend(body);
        bytes.push(0xbb);
        for corrupt in [false, true] {
            if corrupt {
                let last = bytes.len() - 2;
                bytes[last] ^= 0x80;
            }
            for page in [3, 4096] {
                for maximum in [1, 17, 8192] {
                    assert_eq!(run_frames(&bytes, page, maximum, false, corrupt), run_frames(&bytes, page, maximum, true, corrupt));
                    checks += 1;
                }
            }
        }
    }
    println!("Passed {checks} exact scalar-versus-page frame reader and receipt cases.");
}
