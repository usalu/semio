//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢️change-zone-usage-type/🦀️.rs"]
pub mod change_zone_usage_type;
#[path = "../📐️change-zone-vent-method/🦀️.rs"]
pub mod change_zone_vent_method;
#[path = "../🔗change-zone-vent-system-id/🦀️.rs"]
pub mod change_zone_vent_system_id;
#[path = "../➕️insert-zone/🦀️.rs"]
pub mod insert_zone;
#[path = "../➖️remove-zone/🦀️.rs"]
pub mod remove_zone;
#[path = "../🏷️change-zone-name/🦀️.rs"]
pub mod change_zone_name;
#[path = "../🆔️change-zone-id/🦀️.rs"]
pub mod change_zone_id;
#[path = "../🌛️change-zone-unoccupied-ventilation/🦀️.rs"]
pub mod change_zone_unoccupied_ventilation;
#[path = "../🌜️clear-zone-unoccupied-ventilation/🦀️.rs"]
pub mod clear_zone_unoccupied_ventilation;
//#endregion 🪢️Mounts




