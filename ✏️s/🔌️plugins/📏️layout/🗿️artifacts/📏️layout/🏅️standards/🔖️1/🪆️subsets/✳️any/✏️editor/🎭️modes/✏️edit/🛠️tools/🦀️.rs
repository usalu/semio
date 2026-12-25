//! 🛠️ Layout's app-wide interaction tools: Select, Transform and the draw tools, listed in the edit mode and driven by the session's `active_tool_id`.

pub const LAYOUT_TOOLS: [&str; 5] = [select::TOOL_ID, transform::TOOL_ID, draw::DRAW_TOOLS[0].0, draw::DRAW_TOOLS[1].0, draw::DRAW_TOOLS[2].0];

#[path = "🖊️draw/🦀️.rs"]
pub mod draw;
#[path = "🖱️select/🦀️.rs"]
pub mod select;
#[path = "🔄️transform/🦀️.rs"]
pub mod transform;
