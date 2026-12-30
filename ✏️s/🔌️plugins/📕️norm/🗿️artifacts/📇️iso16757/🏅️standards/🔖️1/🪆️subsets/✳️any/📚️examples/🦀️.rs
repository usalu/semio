//! 📚️ ISO 16757 example documents.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "🚫️broken/🦀️.rs"]
pub mod broken;
#[path = "🎬️demo/🦀️.rs"]
pub mod demo;
#[path = "📦️ifc-box/🦀️.rs"]
pub mod ifc_box;
#[cfg(test)]
#[path = "🧪️tests/🗜️pack-twins/🦀️.rs"]
mod pack_twins;
#[cfg(test)]
#[path = "🧪️tests/🏷️name-promise/🦀️.rs"]
mod name_promise;
//#endregion 🪢️Mounts
