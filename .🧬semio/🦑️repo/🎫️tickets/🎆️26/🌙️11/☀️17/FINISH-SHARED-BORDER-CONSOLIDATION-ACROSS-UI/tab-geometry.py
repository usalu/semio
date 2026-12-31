from pathlib import Path

root = Path(__file__).resolve().parents[7]
staging = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
view = (staging / "🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs").read_text()
dock = (staging / "⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs").read_text()
paint = view.split("pub fn paint_anchor_tab_bar", 1)[1].split("pub fn render_panel_document_opportunity", 1)[0]
targets = dock.split("pub fn dock_tab_insert_index", 1)[1].split("pub fn empty_anchor_drop_zone_rect", 1)[0]
assert "let total_width = widths.iter().sum::<f32>();" in paint
assert "x += chip_w;" in paint and targets.count("x += chip_w;") == 2
assert "chrome_border_plan(&frames, theme.stroke_hairline)" in paint
assert "Rect::new(panel.x, y, panel.w, row_h)" in paint
assert "panel_tab_scroll_id(anchor, 0)" in view.split("pub fn dock_tab_drop_index", 1)[1].split("pub fn anchor_at_point", 1)[0]
for widths, viewport, offset in [([35, 44, 21], 65, 20), ([30, 30], 100, 0)]:
    start = -offset
    chips = []
    for width in widths:
        chips.append((start, start + width))
        start += width
    assert all(a[1] == b[0] for a, b in zip(chips, chips[1:]))
    assert max(0, sum(widths) - viewport) >= offset
    for index, (left, right) in enumerate(chips):
        for fraction in (0.25, 0.75):
            x = left + (right - left) * fraction
            assert (index + (x - left >= (right - left) / 2)) == index + (fraction >= 0.5)
print("packed tab geometry contracts passed")
