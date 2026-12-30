mod semio_framework_pixels_raster {
    #[derive(Debug,Default)]
    pub struct RasterImage { pub width:u32, pub height:u32, pub pixels:Vec<u8> }
}
mod semio_framework_value {
    #[derive(Clone,Copy)]
    pub struct Grant { pub maximum_items:usize, pub maximum_depth:usize,
        pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize }
    pub enum ValueRefusalKind { WorkLimit }
    pub struct Fault { pub kind:ValueRefusalKind }
    pub struct RetainedAllocationEffect<'a> { pub allowance:&'a mut u64, pub grant:Grant, pub actual:Option<usize> }
    impl RetainedAllocationEffect<'_> {
        pub fn grant(&self)->Grant { self.grant }
        pub fn remaining_work_units(&self)->Option<u64> { Some(*self.allowance) }
        pub fn actual(&mut self)->&mut Option<usize> { &mut self.actual }
        pub fn performed(&mut self, work:u64)->Result<bool,Fault> {
            if let Some(left)=self.allowance.checked_sub(work) { *self.allowance=left;Ok(true) } else { Ok(false) }
        }
    }
    pub mod retained_clone {
        #[derive(Default)]
        pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize }
    }
}
