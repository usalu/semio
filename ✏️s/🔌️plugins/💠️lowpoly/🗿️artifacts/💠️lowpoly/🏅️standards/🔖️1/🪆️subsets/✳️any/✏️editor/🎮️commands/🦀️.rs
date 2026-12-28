//! 🎮️ Lowpoly editor command handlers.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

//#region 🧩️Modules
#[path = "➕️add-primitive/🦀️.rs"]
pub mod add_primitive;
#[path = "🪜️staged/🦀️.rs"]
pub mod staged;
#[path = "🎥️camera/🦀️.rs"]
pub mod camera;
#[path = "👁️chrome/🦀️.rs"]
pub mod chrome;
#[path = "💬️engagement/🦀️.rs"]
pub mod engagement;
pub use media::document;
pub use semio_s_artifact_lowpoly_lowpoly_commands_media as media;
#[path = "🗑️object/🦀️.rs"]
pub mod object;
#[path = "🔷️mesh-edit/🦀️.rs"]
pub mod mesh_edit;
pub use semio_s_artifact_lowpoly_lowpoly_commands_paint as paint;
#[path = "✏️patch-object/🦀️.rs"]
pub mod patch_object;
#[path = "🗂️selection/🦀️.rs"]
pub mod selection;
#[path = "🎛️operation/🦀️.rs"]
pub mod operation;
#[path = "🌞️sun/🦀️.rs"]
pub mod sun;
pub use semio_s_artifact_lowpoly_lowpoly_commands_transform as transform;
#[path = "🧰️utility/🦀️.rs"]
pub mod utility;
#[path = "🧵️uv/🦀️.rs"]
pub mod uv;
//#endregion 🧩️Modules
