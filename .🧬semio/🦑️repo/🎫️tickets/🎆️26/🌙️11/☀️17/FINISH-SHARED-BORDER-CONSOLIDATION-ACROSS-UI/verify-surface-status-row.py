"""📐 Verify the native status and action cells against SQLite bounds."""
import json
import re
import sqlite3
import subprocess
import sys
from pathlib import Path


def extract(source, name):
    match = re.search(rf"^(?:pub )?fn {name}\(", source, re.MULTILINE)
    if not match:
        raise ValueError(f"Native source has no {name}")
    return source[match.start():source.index("\n}", match.end()) + 2].removeprefix("pub ")


def main():
    fixture, layout, paint, output = map(Path, sys.argv[1:])
    rows = json.loads(fixture.read_text(encoding="utf-8"))
    layout = layout.read_text(encoding="utf-8")
    paint = paint.read_text(encoding="utf-8")
    geometry = "\n".join([
        extract(paint, "surface_overlay_row_box"),
        extract(paint, "rects_overlap"),
        extract(paint, "chrome_panel_axis_reserve"),
        extract(layout, "chrome_panel_safe_area"),
        extract(layout, "surface_overlay_row_origin"),
        extract(layout, "surface_overlay_cells"),
    ])
    code = """
#[derive(Clone, Copy)]
struct Rect { x: f32, y: f32, w: f32, h: f32 }
impl Rect { fn new(x: f32, y: f32, w: f32, h: f32) -> Self { Self { x, y, w, h } } }
struct Theme { gap_standard: f32, control_height: f32 }
#[derive(PartialEq)]
enum SafeAreaYield { Inline, Block, Either }
#[derive(Default)]
struct ChromePanelSafeArea { inline: f32, block: f32 }
enum PanelAnchor { TopLeft }
impl PanelAnchor {
    fn vertical(&self) -> &'static str { "top" }
    fn horizontal(&self) -> &'static str { "left" }
}
"""
    cases = []
    with sqlite3.connect(":memory:") as database:
        for row in rows:
            theme_height, gap = 24, 4
            x, y = 4, 40
            action = int(row.get("hasAction", True))
            preferred = 124 if row["locale"] == "en" else 188
            width, height, panel = (row[key] for key in ("width", "height", "panelWidth"))
            expected = database.execute("""
                WITH row_bounds AS (
                    SELECT :x + :gap + :panel AS leading, :x + :width - :gap AS trailing
                ), cell AS (
                    SELECT leading, trailing, MIN(:preferred, trailing - leading -
                        CASE WHEN :action THEN MIN(0.5 * (trailing - leading), 4 * :h) ELSE 0 END) AS status
                    FROM row_bounds
                )
                SELECT leading, :y + :gap, status, leading + status, trailing - (leading + status)
                FROM cell
            """, dict(x=x, y=y, gap=gap, panel=panel, width=width, preferred=preferred, action=action, h=theme_height)).fetchone()
            name = json.dumps(row["name"])
            numbers = ", ".join(f"{float(value)}f32" for value in expected)
            cases.append(f"""
    let bounds = Rect::new({x}.0, {y}.0, {width}.0, {height}.0);
    let panels = if {panel} > 0 {{ vec![Rect::new({x}.0, {y}.0, {panel}.0, {height}.0)] }} else {{ vec![] }};
    let theme = Theme {{ gap_standard: {gap}.0, control_height: {theme_height}.0 }};
    let origin = surface_overlay_row_origin(&theme, bounds, &panels);
    let (status, action) = surface_overlay_cells(origin, bounds.x + bounds.w - theme.gap_standard,
        theme.control_height, {preferred}.0, {str(bool(action)).lower()});
    assert_eq!([status.x, status.y, status.w, action.x, action.w], [{numbers}], "{{}}", {name});
    assert_eq!(status.x + status.w, action.x);
    assert_eq!((status.y, status.h), (action.y, action.h));
""")
    source = output / "surface-status-row.rs"
    binary = output / ("surface-status-row.exe" if sys.platform == "win32" else "surface-status-row")
    source.write_text(code + geometry + "\nfn main() {\n" + "\n".join(cases) + "\n}\n", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)
    print(f"SQLite and the Rust overlay cells agreed on {len(rows)} surface rows")


if __name__ == "__main__":
    main()
