use std::mem::size_of;
use semio_framework_value_paged_list::PagedList;
use semio_framework_value_retirement::controlled::ControlledRetirement;
#[no_mangle] pub static PAGE:[u8;size_of::<Option<PagedList<u8,1>>>()]=[0;size_of::<Option<PagedList<u8,1>>>()];
#[no_mangle] pub static RETIRE:[u8;size_of::<Option<ControlledRetirement<PagedList<u8,1>>>>()]=[0;size_of::<Option<ControlledRetirement<PagedList<u8,1>>>>()];
