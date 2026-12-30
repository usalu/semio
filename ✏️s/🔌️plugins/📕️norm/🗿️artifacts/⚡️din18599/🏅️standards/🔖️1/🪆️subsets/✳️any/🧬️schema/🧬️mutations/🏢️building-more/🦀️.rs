//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../0️⃣️change-stated-zero/🦀️.rs"]
pub mod change_stated_zero;
#[path = "../🕳️remove-stated-zero/🦀️.rs"]
pub mod remove_stated_zero;
#[path = "../⚖️change-geg-qp-factor/🦀️.rs"]
pub mod change_geg_qp_factor;
#[path = "../📦change-heated-volume-m3/🦀️.rs"]
pub mod change_heated_volume_m3;
#[path = "../🧮change-method/🦀️.rs"]
pub mod change_method;
#[path = "../📐️change-net-floor-area-m2/🦀️.rs"]
pub mod change_net_floor_area_m2;
#[path = "../🏷️change-use-class/🦀️.rs"]
pub mod change_use_class;
//#endregion 🪢️Mounts
