from pathlib import Path
import json
import sys

ticket, picture = map(Path, sys.argv[1:])
source = picture.joinpath("🦀️.rs").read_text()
law = json.loads(picture.joinpath("🧪️authority", "🔣️.json").read_text())["transformedExtent"]
body = source[source.index("struct RootExtents("):source.index("/// 🔁️ A scene's build")].strip()
initial = "\n".join(f"    corners[{i}] = [{float(x)}, {float(y)}];" for i,x,y in law["initial"])
updates = "\n".join(
    f"    extents.replace({row['slot']}, {list(map(float,row['corner']))});\n"
    f"    assert_eq!(extents.corner(), {list(map(float,row['maximum']))});"
    for row in law["updates"]
)
main = f"""fn main() {{
    let mut corners = vec![[0.0; 2]; {law["rootCount"]}];
{initial}
    let mut extents = RootExtents::measure(corners.len(), |index| corners[index]);
{updates}
    for size in 0..257 {{
        let mut corners = vec![[0.0_f64; 2]; size];
        let mut extents = RootExtents::measure(size, |index| corners[index]);
        for tick in 0..size * 2 {{
            let slot = (tick * 101) % size;
            corners[slot] = [((tick * 43) % 709) as f64, ((tick * 59) % 103) as f64];
            extents.replace(slot, corners[slot]);
            let maximum = corners.iter().fold([0.0_f64; 2], |max, row| [max[0].max(row[0]), max[1].max(row[1])]);
            assert_eq!(extents.corner(), maximum);
        }}
    }}
    println!("Extracted production extent tree passed the shared fixture and 257 root counts");
}}"""
out = ticket.joinpath("🗑️generated", "root-extents.rs")
out.parent.mkdir(exist_ok=True)
out.write_text(f"#[derive(Default)]\n{body}\n{main}\n")
