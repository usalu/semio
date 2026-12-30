//! 🚰️ Standalone PSD test adapter importing real first-party compression and checksum sources.
#![allow(dead_code)]
extern crate self as semio_framework_value;

#[derive(Debug)]
pub struct ValueError;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind {
    Canceled,
    AllocationFailed,
    InvariantViolated,
    OwnershipLimit,
    WorkLimit,
}
impl ValueError {
    pub fn new(_: ValueRefusalKind, _: impl Into<String>) -> Self { Self }
    pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self {
        Self
    }
    pub fn invariant(_: &'static str) -> Self {
        Self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetirementDemand {
    pub copy_bytes: usize,
    pub capacity_bytes: usize,
    pub release_bytes: usize,
    pub depth: usize,
}
#[derive(Debug, Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub retained_capacity_bytes: usize,
}
pub struct RetainedWorkOutcome<T, E> {
    pub result: Result<T, E>,
    pub work: u64,
}
pub struct RetainedAllocationGrant {
    pub maximum_items: usize,
    pub maximum_capacity_bytes: usize,
}
pub struct RetainedAllocationEffect<'a>(std::marker::PhantomData<&'a mut ()>);
impl RetainedAllocationEffect<'_> {
    pub fn performed_boundary(&self) -> u64 {
        panic!("this harness does not exercise funded inflation")
    }
    pub fn grant(&self) -> RetainedAllocationGrant {
        panic!("this harness does not exercise funded inflation")
    }
    pub fn funds(&self, _: RetirementDemand, _: u64) -> Result<bool, ValueError> {
        panic!("this harness does not exercise funded inflation")
    }
    pub fn actual(&mut self) -> &mut Option<usize> {
        panic!("this harness does not exercise funded inflation")
    }
    pub fn performed(&mut self, _: u64) -> Result<bool, ValueError> {
        panic!("this harness does not exercise funded inflation")
    }
    pub fn performed_since(&self, _: u64) -> Result<u64, ValueError> {
        panic!("this harness does not exercise funded inflation")
    }
}

#[cfg(not(psd_real_deflate))]
pub struct DeflateEncodeProgress;
#[cfg(not(psd_real_deflate))]
pub trait DeflateEncodeControl {
    fn admit(&mut self, bytes: usize) -> Result<(), ValueError>;
    fn checkpoint(&mut self, progress: DeflateEncodeProgress) -> Result<(), ValueError>;
}
#[cfg(not(psd_real_deflate))]
pub fn deflate_controlled(_: &[u8], _: &mut dyn DeflateEncodeControl) -> Result<Vec<u8>, ValueError> {
    panic!("this harness does not exercise the DEFLATE encoder")
}

#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/📋️errors-and-tables/🦀️.rs"]
mod errors_and_tables;
pub use errors_and_tables::*;
#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🔁️bit-io-and-huffman/🦀️.rs"]
mod bit_io_and_huffman;
use bit_io_and_huffman::*;
#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🧱️inflate-state/🦀️.rs"]
mod inflate_state;
pub use inflate_state::*;
#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🚰️inflater/🦀️.rs"]
mod inflater;
pub use inflater::*;
#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/☑️checksum/🦀️.rs"]
pub mod checksum;

#[cfg(psd_real_deflate)]
#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/📤️deflate-encoder/🦀️.rs"]
mod deflate_encoder;
#[cfg(psd_real_deflate)]
pub use deflate_encoder::*;
