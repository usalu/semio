"""🪢 Run the native band layout against the shared history-control labels."""
import json
import os
from pathlib import Path
import subprocess

root = Path(__file__).parent
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
engine = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
source = engine / "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/⏪️time-travel/🦀️.rs"
fixture = engine / "🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🧫️time-travel-band/🔣️.json"
corpus = json.loads(fixture.read_text(encoding="utf-8"))
widest = max(corpus["cases"], key=lambda row: len(row["controls"]))
code = source.read_text(encoding="utf-8")

def function(name):
    start = code.index(f"fn {name}(")
    return code[start:code.index("\n}", start) + 2]

labels = [
    [corpus["labels"]["ui.timeTravel." + control["control"]]["normal"][locale] for control in widest["controls"]]
    for locale in ("en", "de")
]
rust_labels = ", ".join("&[" + ", ".join(json.dumps(label, ensure_ascii=False) for label in row) + "][..]" for row in labels)
harness = """#![allow(dead_code)]
#[derive(Clone, Copy)]
struct Rect { x: f32, y: f32, w: f32, h: f32 }
impl Rect { fn new(x: f32, y: f32, w: f32, h: f32) -> Self { Self { x, y, w, h } } }
struct Theme { padding_standard: f32, gap_standard: f32, font_size_small: f32 }
impl Theme { fn size_large(&self) -> f32 { 28.0 } }
struct ChromeBandLine { text: String, rect: Rect }
struct ChromeBandLayout { band: Rect, lines: Vec<ChromeBandLine>, buttons: Vec<Rect> }
""" + function("chrome_band_wrap") + "\n" + function("chrome_band_layout") + """
#[test]
fn the_chrome_band_shares_horizontal_and_wrapped_edges() {
    let labels = [LABELS];
    let theme = Theme { padding_standard: 6.0, gap_standard: 6.0, font_size_small: 12.0 };
    let mut wraps = 0;
    for labels in labels {
        for width in [155.0, 375.0, 768.0, 1440.0] {
            let layout = chrome_band_layout("History editing · Reviewing changes", " · ", labels, 800.0, width, width, &theme);
            for pair in layout.buttons.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a.y == b.y {
                    assert!((a.x + a.w - b.x).abs() < 0.01);
                } else {
                    wraps += 1;
                    assert!((a.y + a.h - b.y).abs() < 0.01);
                }
            }
        }
    }
    assert!(wraps > 0);
}
"""
temp = generated / "chrome-band-edges.rs"
binary = generated / ("chrome-band-edges.exe" if os.name == "nt" else "chrome-band-edges")
temp.write_text(harness.replace("LABELS", rust_labels), encoding="utf-8")
subprocess.run(["rustc", "--edition=2021", "--crate-name", "native_chrome_band_edges", "--test", str(temp), "-o", str(binary)], check=True)
subprocess.run([str(binary.resolve())], check=True)
