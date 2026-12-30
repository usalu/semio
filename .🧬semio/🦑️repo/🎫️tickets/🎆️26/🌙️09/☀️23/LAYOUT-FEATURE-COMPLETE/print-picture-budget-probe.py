"""🖨️ Proves the live raster-budget planner against the portable print fixture."""
from pathlib import Path
import json
import subprocess
import sys

export, scratch = map(Path, sys.argv[1:3])
scratch.mkdir(parents=True, exist_ok=True)
root = export / "🪆️reduce"
law = json.loads((root / "🧫️fixtures/print-resolution-budget.json").read_text())
source = (root / "🦀️.rs").read_text()
density = next(line for line in source.splitlines() if line.startswith("const PDF_IMAGE_DENSITY:"))
size = source[source.index("#[derive(Clone, Copy)]"):source.index("/// 🎨️ The alpha-weighted")]
target = source[source.index("impl ImagePlan {"):source.index("/// 📏️ The turn that reduces")]
math = r"""
const MAX_LAYOUT_EXPORT_PIXELS: u64 = PRINT_LIMIT;
#[derive(Clone, Copy, PartialEq, Eq)]
enum LayoutExportKind { Pdf, Png, Svg }
struct Raster { width: u32, height: u32 }
enum PdfItem {
    Image { width: f64, height: f64, card: Option<usize>, placeholder: bool, raster: Option<Raster> },
    Rect
}
mod faithful_primitives {
    use super::*;
    pub fn image_affine(_: &PdfItem) -> Option<[f64; 6]> { Some([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]) }
}
mod production {
    use super::*;
    REDUCE_SIZE
    REDUCE_TARGET

    pub fn compare(rows: &[((u32, u32), (f64, f64), u64, (u32, u32))]) {
        for kind in [LayoutExportKind::Pdf, LayoutExportKind::Png] {
            let at = |i: usize| {
                let (source, shown, _, _) = rows[i];
                PdfItem::Image { width: shown.0, height: shown.1, card: None, placeholder: false,
                    raster: Some(Raster { width: source.0, height: source.1 }) }
            };
            let scale = PNG_DPI / 72.0;
            let plan = (0..rows.len()).try_fold(ImageBudget::default(), |budget, index| budget.with_item(kind, scale, &at(index))).unwrap();
            let mut used = 0u64;
            for (index, (_, _, allowance, expected)) in rows.iter().enumerate() {
                let plan = plan.plan(kind, scale, &at(index));
                assert_eq!(plan.budget, *allowance);
                let actual = plan.target(&at(index)).unwrap().0;
                assert_eq!(actual, *expected);
                used += u64::from(actual.0) * u64::from(actual.1);
            }
            assert!(used <= MAX_LAYOUT_EXPORT_PIXELS);
        }
    }

    pub fn limits() {
        let kind = LayoutExportKind::Pdf;
        let item = PdfItem::Image { width: 360.0, height: 480.0, card: None, placeholder: false, raster: None };
        let empty = ImageBudget::default().with_item(kind, 1.0, &PdfItem::Rect).unwrap();
        assert_eq!(empty.placements, 0);
        let full = ImageBudget { placements: MAX_LAYOUT_EXPORT_PIXELS, demand: u128::from(MAX_LAYOUT_EXPORT_PIXELS) };
        assert_eq!(full.with_item(kind, 1.0, &item).err().unwrap(), "layout-export-image-pixel-limit");
        let preview = ImageBudget::default().with_item(LayoutExportKind::Svg, 1.0, &item).unwrap();
        assert_eq!((preview.placements, preview.demand), (0, 0));
        let skinny = SKINNY;
        assert_eq!(reduced_size(skinny.0, skinny.1, PDF_IMAGE_DENSITY, skinny.2), skinny.3);
        let old_first = reduced_size((1500, 2000), (360.0, 480.0), PDF_IMAGE_DENSITY, MAX_LAYOUT_EXPORT_PIXELS / 2);
        let old_last = reduced_size((1500, 2000), (360.0, 480.0), PDF_IMAGE_DENSITY, MAX_LAYOUT_EXPORT_PIXELS - 1024);
        assert_eq!(old_first, (1254, 1672));
        assert_eq!(old_last, (1500, 2000));
    }
}
fn main() {
    ORACLE_CASES
    production::limits();
}
"""


def row(source, shown, allowance, retained):
    return f"(({source[0]}, {source[1]}), ({float(shown[0])}, {float(shown[1])}), {allowance}, ({retained[0]}, {retained[1]}))"


cases = []
for case in law["cases"]:
    rows = []
    for name, allowance, expected in zip(case["order"], case["allowance"], case["retained"], strict=True):
        picture = law["placements"][name]
        rows.append(row(picture["source"], picture["shown"], allowance, expected))
    cases.append("production::compare(&[" + ", ".join(rows) + "]);")
skinny = law["skinny"]
math = (math.replace("PRINT_LIMIT", str(law["limit"]))
        .replace("REDUCE_SIZE", density + "\n" + size)
        .replace("REDUCE_TARGET", target)
        .replace("ORACLE_CASES", "\n".join(cases))
        .replace("PNG_DPI", str(float(law["resolution"]["png"])))
        .replace("SKINNY", row(skinny["source"], skinny["shown"], skinny["budget"], skinny["retained"])))
exe = scratch / ("print-budget.exe" if sys.platform == "win32" else "print-budget")
subprocess.run(
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", "-o", str(exe), "-"],
    text=True, input=math, check=True,
)
subprocess.run([str(exe.resolve())], check=True)
print("Actual production budget and dimensions passed for PDF/PNG, both page orders, pressure, repeated placements and skinny limits.")
