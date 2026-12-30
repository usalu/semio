mod semio_framework_pixels_raster {
    #[derive(Debug, Default)]
    pub struct RasterImage { pub width: u32, pub height: u32, pub pixels: Vec<u8> }
}

mod semio_framework_value {
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum ValueRefusalKind { WorkLimit }
    pub struct Fault { pub kind: ValueRefusalKind }

    pub mod retained_clone {
        #[derive(Default, Clone, Copy)]
        pub struct RetainedCloneGrant {
            pub maximum_items: usize,
            pub maximum_copy_bytes: usize,
            pub maximum_capacity_bytes: usize,
            pub maximum_release_bytes: usize,
            pub maximum_depth: usize,
        }
        #[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
        pub struct RetainedCloneProgress {
            pub copied_items: usize,
            pub copied_bytes: usize,
            pub retained_capacity_bytes: usize,
            pub released_bytes: usize,
        }
        impl RetainedCloneProgress {
            pub fn fits(self, grant: RetainedCloneGrant) -> bool {
                self.copied_items <= grant.maximum_items &&
                self.copied_bytes <= grant.maximum_copy_bytes &&
                self.retained_capacity_bytes <= grant.maximum_capacity_bytes &&
                self.released_bytes <= grant.maximum_release_bytes
            }
        }
    }

    use retained_clone::RetainedCloneGrant;
    pub struct RetainedAllocationEffect<'a> {
        pub remaining: &'a mut u64,
        pub actual_bytes: &'a mut Option<usize>,
        pub grant: RetainedCloneGrant,
        pub start: u64,
    }
    impl RetainedAllocationEffect<'_> {
        pub fn grant(&self) -> RetainedCloneGrant { self.grant }
        pub fn remaining_work_units(&self) -> Result<u64, Fault> { Ok(*self.remaining) }
        pub fn actual(&mut self) -> &mut Option<usize> { self.actual_bytes }
        pub fn performed_work(&self) -> u128 { u128::from(self.start - *self.remaining) }
        pub fn performed(&mut self, work: u64) -> Result<bool, Fault> {
            if let Some(remaining) = self.remaining.checked_sub(work) {
                *self.remaining = remaining;
                Ok(true)
            } else {
                Ok(false)
            }
        }
        pub fn nested(&mut self, grant: RetainedCloneGrant) -> RetainedAllocationEffect<'_> {
            let start = *self.remaining;
            RetainedAllocationEffect { remaining: self.remaining, actual_bytes: self.actual_bytes, grant, start }
        }
    }
}

mod semio_framework_pixels_png {
    pub mod png_decoding {
        use crate::semio_framework_pixels_raster::RasterImage;
        use crate::semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetainedAllocationEffect};
        pub enum PngDecodeError { WorkLimit, AllocationFailed, Cancelled, Unused }
        pub struct PngDecodeInput { pub data: Vec<u8>, pub max_pixels: usize, pub max_bytes: usize, pub max_chunks: usize }
        pub struct PngDecodeJob;
        pub struct PngDecodeProgress { pub pixels: usize, pub total_pixels: usize, pub done: bool }
        impl PngDecodeJob {
            pub fn new(_: PngDecodeInput) -> Result<Self, (PngDecodeError, PngDecodeInput)> { unreachable!() }
            pub fn next_work_unit_demand(&self) -> Result<u64, PngDecodeError> { unreachable!() }
            pub fn next_copy_byte_demand(&self) -> Result<usize, PngDecodeError> { unreachable!() }
            pub fn next_capacity_byte_demand(&self) -> Result<usize, PngDecodeError> { unreachable!() }
            pub fn next_depth_demand(&self) -> Result<usize, PngDecodeError> { unreachable!() }
            pub fn last_turn_progress(&self) -> RetainedCloneProgress { unreachable!() }
            pub fn advance(&mut self, _: &mut RetainedAllocationEffect<'_>) -> Result<(PngDecodeProgress, RetainedCloneProgress), PngDecodeError> { unreachable!() }
            pub fn take_result(&mut self, _: RetainedCloneGrant) -> Result<Option<(RasterImage, RetainedCloneProgress)>, PngDecodeError> { unreachable!() }
        }
    }
}
