//! 🪵️ EN 1995 panels mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-panel-strength-class/🦀️.rs"]
pub mod change_panel_strength_class;
#[path = "../🧱️change-panel-service-class/🦀️.rs"]
pub mod change_panel_service_class;
#[path = "../🧱️change-panel-load-duration/🦀️.rs"]
pub mod change_panel_load_duration;
#[path = "../🧱️change-panel-span/🦀️.rs"]
pub mod change_panel_span;
#[path = "../🧱️change-panel-width/🦀️.rs"]
pub mod change_panel_width;
#[path = "../🧱️change-panel-load/🦀️.rs"]
pub mod change_panel_load;
#[path = "../🧱️change-panel-fire-duration/🦀️.rs"]
pub mod change_panel_fire_duration;
//#endregion 🪢️Mounts
