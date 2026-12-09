//! 🛠️ Layout's app-wide interaction tools: Select and Transform, listed in the edit mode and driven by the session's `active_tool_id`.

pub const LAYOUT_TOOLS: [&str; 2] = [select::TOOL_ID, transform::TOOL_ID];

#[path = "🖱️select/🦀️.rs"]
pub mod select;
#[path = "🔄️transform/🦀️.rs"]
pub mod transform;
