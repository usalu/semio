"""🧊️ The wgpu shell draws the engine's label rows as published: no refitting."""
from patch import *

p = OS + "📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🏷️labels-and-overlays/🦀️.rs"
sub(p, "const DAG_LABEL_SCREEN_PX: f32 = 11.0;\n\nconst LABEL_INSET: f32 = 0.88;\n\n", "")
cut(p, "/// 🔠️ Smallest font an overlay label is allowed to shrink to.", "fn label_overlay_fill", "")
cut(p, "/// 📐️ The host publishes the caption's own screen budget", "pub fn paint_node_graph_labels", """/// 📰️ Draws one row of the engine's label frame: the text is already chosen and measured, so it is never refitted here.
fn paint_label_overlay_row(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, cam_x: f64, cam_y: f64, zoom: f64, row: &Value, chrome: &LabelInteractionChrome) {
    let role = row.get("role").and_then(|v| v.as_str()).unwrap_or("");
    let text = row.get("text").and_then(|v| v.as_str()).unwrap_or("");
    if text.is_empty() || !matches!(role, "title" | "port" | "value" | "type" | "summary" | "error" | "control") {
        return;
    }
    let number = |key: &str| row.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let font_px = number("px") as f32;
    let node_id = row.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let ghost = row.get("ghost").and_then(|v| v.as_bool()).unwrap_or(false);
    let (anchor_x, anchor_y) = world_to_screen_inner(inner, cam_x, cam_y, zoom, number("x"), number("y"));
    let (text_w, text_h) = ctx.atlas.measure_text(text, font_px);
    let tx = match row.get("align").and_then(|v| v.as_str()) {
        Some("left") => anchor_x,
        Some("right") => anchor_x - text_w,
        _ => anchor_x - text_w * 0.5,
    };
    let fill = match row.get("tone").and_then(|v| v.as_str()) {
        Some("secondary") => ctx.theme.text_muted,
        _ => label_overlay_fill(ctx.theme, node_id, ghost, chrome),
    };
    let dimmed = chrome.dimmed_ids.iter().any(|id| id == node_id);
    let alpha = number("opacity") as f32 * if ghost { 0.85 } else if dimmed { 0.5 } else { 1.0 };
    draw_text_overlay(ctx, text, tx, anchor_y + text_h * 0.5, font_px, fill.with_alpha(fill.a * alpha));
}

""")
commit()
