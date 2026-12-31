//! 🧪️ Public program bridge laws.

use semio_framework::kernel::Fault;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_program_bridge::ProgramFault;
use semio_renderer_wgpu_program_bridge::{
    extension_fault, route_extension_invoke, settle_extension_answer, window_engagements_from_section,
    window_measures_from_section, ExtensionAnswer, ExtensionRoute, ExtensionTarget,
    EXTENSION_ANSWER_CEILING_BYTES, EXTENSION_REQUEST_CEILING_BYTES,
};
use semio_ui_declaration::layout::WindowMeasure;
use ui_contract::{SurfaceId, UiDocumentLease};

#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/📏️wgpu-window-measures-section/🦀️.rs"]
mod window_measures_section_tests;
#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/🎬️wgpu-window-engagements-section/🦀️.rs"]
mod window_engagements_section_tests;
#[cfg(not(target_arch = "wasm32"))]
#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/📦️frame/🦀️.rs"]
mod frame_tests;
#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/🔀️extension-invoke/🦀️.rs"]
mod extension_invoke_tests;
#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/📡️wgpu-document-backbone-effect/🦀️.rs"]
mod document_backbone_effect_tests;

#[cfg(not(target_arch = "wasm32"))]
#[path = "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/🧰️native-extension-store/🦀️.rs"]
mod native_extension_store_tests;
