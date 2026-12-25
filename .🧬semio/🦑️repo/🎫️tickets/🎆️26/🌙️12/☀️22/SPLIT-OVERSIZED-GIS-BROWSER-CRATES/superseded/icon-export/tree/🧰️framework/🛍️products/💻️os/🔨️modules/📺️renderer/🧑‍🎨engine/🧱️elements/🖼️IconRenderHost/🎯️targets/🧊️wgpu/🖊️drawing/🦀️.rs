//! 🖊️ The icon drawing: the render request model, the admission of one export request and the bounded SVG export of one posed model.

extern crate infinite_canvas as infinite_world;

#[path = "../../../../🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/📐️request/🦀️.rs"]
pub mod request;
#[path = "🛂️validation/🦀️.rs"]
mod validation;
pub use validation::{validate_request, IconExportFormat, ValidatedIconExportRequest};
#[path = "../📤️export/📐️svg/🦀️.rs"]
mod svg;
pub use svg::{IconSvgExport, IconSvgModel, IconSvgParts, IconSvgRejected};
#[cfg(any(test, feature = "testkit"))]
#[path = "../../../🧪️tests/📤️svg-subject/🦀️.rs"]
pub mod testkit;
