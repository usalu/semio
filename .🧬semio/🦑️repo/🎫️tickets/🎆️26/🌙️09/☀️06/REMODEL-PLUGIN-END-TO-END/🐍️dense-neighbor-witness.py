"""🧭️ Check actual Rust neighbor order and allocations with an independent SQLite stencil."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path


owner = Path(__file__).resolve().parent
workspace = owner.parents[6]
dense = workspace / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🌫️dense"
source = (dense / "🧩️patch-match-stereo/🦀️.rs").read_text()
function = source[source.index("fn neighbor_offsets("):source.index("\n}\n", source.index("fn neighbor_offsets(")) + 3]
output = owner / "🗑️generated/28/dense-neighbors"
output.mkdir(parents=True, exist_ok=True)
fixtures = json.loads((dense / "🧪️tests/🧫️fixtures/neighbors.json").read_text())
rows = []
with sqlite3.connect(":memory:") as db:
    for name, width, height, x, y, expected in fixtures:
        query = """
        with offsets(dx, dy, ordinal) as (values (-1, 0, 0), (1, 0, 1), (0, -1, 2), (0, 1, 3)),
        candidates(x, y, ordinal) as (select :x + dx, :y + dy, ordinal from offsets)
        select x,y from candidates where x >= 0 and x < :w and y >= 0 and y < :h order by ordinal
        """
        result = db.execute(query, {"x": x, "y": y, "w": width, "h": height}).fetchall()
        assert result == [tuple(point) for point in expected], name
        pairs = ",".join(f"({a}, {b})" for a, b in result)
        rows.append(f'("{name}", {x}u32, {y}u32, {width}u32, {height}u32, &[{pairs}])')
fixture = ",\n".join(rows)
test = r"""
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Measured;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Measured = Measured;
unsafe impl GlobalAlloc for Measured {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        unsafe { System.dealloc(address, layout) }
    }
}
fn main() {
    let cases: &[(&str, u32, u32, u32, u32, &[(u32, u32)])] = &[VECTORS];
    for &(id, x, y, width, height, expected) in cases {
        let start = ALLOCATIONS.load(Ordering::Relaxed);
        let mut actual = neighbor_offsets(x, y, width, height).into_iter();
        for &point in expected {
            assert_eq!(actual.next(), Some(point), "{id}");
        }
        assert_eq!(actual.next(), None, "{id}");
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed) - start, 0, "{id}: propagation stencil allocates");
    }
}
"""
rust = output / "neighbors.rs"
binary = output / ("neighbors.exe" if sys.platform == "win32" else "neighbors")
rust.write_text(function + test.replace("VECTORS", fixture))
compiler = Path(sys.argv[1]).resolve(strict=True)
subprocess.run([str(compiler), "--edition=2024", str(rust), "-o", str(binary)], check=True, timeout=12)
subprocess.run([str(binary)], check=True, timeout=30)
print(f"{len(fixtures)} stencils match the independent SQLite result with zero heap allocations")
