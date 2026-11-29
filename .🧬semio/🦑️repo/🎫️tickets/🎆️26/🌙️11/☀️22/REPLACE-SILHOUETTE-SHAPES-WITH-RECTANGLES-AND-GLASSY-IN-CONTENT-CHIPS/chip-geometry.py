"""📏 Exercise the native rectangle helpers without building the renderer graph."""
from pathlib import Path
import os
import subprocess

root = Path.cwd()
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
ui = root / "🧰️framework/🔨️modules/🖱️ui"
dock = next(root.glob("🧰️framework/🛍️products/💻️os/**/🛰️Dock/🎯️targets/🧊️wgpu"))
rect = next(ui.glob("**/🎭️theme/📐️geometry/🦀️.rs"))
source = next(dock.glob("🏷️tab-chrome-and-layout-edits/🦀️.rs")).read_text()
start = source.index("fn corner_strip(")
end = source.index("\n}", start) + 2
harness = generated / "chip_geometry.rs"
harness.write_text(f'#[path = r"{rect}"] mod geometry;\nuse geometry::Rect;\n'
    + "#[derive(Clone, Copy)] enum WindowStackCorner { TopLeft, TopRight, BottomLeft, BottomRight }\n"
    + source[start:end] + """
fn main() {
    use WindowStackCorner::*;
    for width in [0., 1., 16., 48., 360.] {
        for height in [0., 1., 12., 28., 240.] {
            let frame = Rect::new(40., 60., width, height);
            for corner in [TopLeft, TopRight, BottomLeft, BottomRight] {
                let chip = corner_strip(frame, corner, 96., 24.);
                assert_eq!((chip.w, chip.h), (width.min(96.), height.min(24.)));
                assert_eq!(chip.x, match corner { TopLeft | BottomLeft => 40., _ => 40. + width - chip.w });
                assert_eq!(chip.y, match corner { TopLeft | TopRight => 60., _ => 60. + height - chip.h });
                assert_eq!(chip.intersection(frame), (width > 0. && height > 0.).then_some(chip));
            }
        }
    }
}
""")
binary = generated / ("chip_geometry.exe" if os.name == "nt" else "chip_geometry")
subprocess.run(["repo", "tools", "exec", "rustc", "--", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print("100 native corner cases passed")
