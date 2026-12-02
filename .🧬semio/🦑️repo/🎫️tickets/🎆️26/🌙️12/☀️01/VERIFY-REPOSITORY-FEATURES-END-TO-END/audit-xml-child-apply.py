"""🧪 Exercise clone counts and XML child edit order through the current apply body."""

import os
from pathlib import Path
import subprocess
import sys


SHIMS = r'''
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

extern crate self as semio_s_artifact_stdio_contract;
fn ordered_unique_descending(indices: &[usize]) -> Vec<usize> {
    let mut result = indices.to_vec();
    result.sort_unstable_by(|a,b| b.cmp(a));
    result.dedup();
    result
}

static COUNTS: [AtomicUsize; 6] = [const { AtomicUsize::new(0) }; 6];

#[derive(Debug, PartialEq)]
struct XmlNode { id: usize, value: u32 }

impl Clone for XmlNode {
    fn clone(&self) -> Self {
        COUNTS[self.id].fetch_add(1, Relaxed);
        Self { id: self.id, value: self.value }
    }
}

struct XmlChildModified { index: usize, diff: u32 }
struct XmlChildAdded { index: usize, item: XmlNode }

struct XmlChildrenDiff {
    removed: Vec<usize>,
    modified: Vec<XmlChildModified>,
    added: Vec<XmlChildAdded>,
}

fn apply_node_diff(node: &XmlNode, change: &u32) -> XmlNode {
    XmlNode { id: node.id, value: node.value + change }
}
'''

CHECK = r'''
fn main() {
    let base: Vec<_> = (0..4).map(|id| XmlNode { id, value: id as u32 }).collect();
    let diff = XmlChildrenDiff {
        removed: vec![2],
        modified: vec![XmlChildModified { index: 1, diff: 14 }],
        added: vec![XmlChildAdded { index: 2, item: XmlNode { id: 4, value: 42 } }, XmlChildAdded { index: 0, item: XmlNode { id: 5, value: 50 } }],
    };
    let next = apply_children_diff(&base, &diff);
    assert_eq!(base.iter().map(|node| node.value).collect::<Vec<_>>(), [0,1,2,3]);
    let result: Vec<_> = next.iter().map(|node| node.value).collect();
    assert_eq!(result, [50,0,42,15,3]);
    println!("sequence {}", result.iter().map(u32::to_string).collect::<Vec<_>>().join(" "));
    let clones: Vec<_> = COUNTS.iter().map(|count| count.load(Relaxed)).collect();
    println!("clones {}", clones.iter().map(usize::to_string).collect::<Vec<_>>().join(" "));
}
'''


def main():
    """🔬 Compile actual child application, then compare its numeric row with OpenPyXL."""
    folder = Path(__file__).resolve().parent / "🗑️generated"
    source = Path(sys.argv[1]).read_text(encoding="utf-8")
    start = source.index("fn apply_children_diff(")
    end = source.index("//#endregion 🔖️Apply", start)
    assert source[start:end].count("fn ") == 1
    harness = folder / "xml-child-apply.rs"
    binary = folder / ("xml-child-apply.exe" if os.name == "nt" else "xml-child-apply")
    harness.write_text(f"{SHIMS}\n{source[start:end]}\n{CHECK}", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(harness), "-o", str(binary)], check=True)
    sequence, clones = subprocess.check_output([str(binary)], text=True).splitlines()
    sys.path.insert(0, str(folder / "openpyxl"))
    import openpyxl

    package = folder / "xml-child-apply-oracle.xlsx"
    book = openpyxl.Workbook()
    row = book.active
    row.append([0,1,2,3])
    row["B1"] = row["B1"].value + 14
    row.delete_cols(3)
    row.insert_cols(1)
    row["A1"] = 50
    row.insert_cols(3)
    row["C1"] = 42
    book.save(package)
    with package.open("rb") as stream:
        readback = list(openpyxl.load_workbook(stream).active.values)[0]
    assert [int(value) for value in sequence.split()[1:]] == list(readback)
    counts = [int(value) for value in clones.split()[1:]]
    print(f"XML child edit order matches OpenPyXL; clone counts {counts}")
    assert counts == [1,0,0,1,1,1], "the original modified or removed subtree was cloned"


if __name__ == "__main__":
    main()
