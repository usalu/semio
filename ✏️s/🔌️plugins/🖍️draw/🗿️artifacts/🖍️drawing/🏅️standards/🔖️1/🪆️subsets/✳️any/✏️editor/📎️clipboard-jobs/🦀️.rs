//! 📎️ Drawing editor clipboard jobs: the retained copy, cut, paste and duplicate job with the completion custody it publishes through, generic over the owning app.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

#[path = "../📋️clipboard/🧵️job/🦀️.rs"]
pub mod clipboard_job;
#[path = "../📬️completion/🦀️.rs"]
pub mod completion;
