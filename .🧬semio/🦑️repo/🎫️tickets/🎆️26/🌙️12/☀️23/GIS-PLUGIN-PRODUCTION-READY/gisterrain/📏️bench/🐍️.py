"""📏️ Compiles the real terrain kernels against small stubs with plain rustc, to time them and to print their outputs.

Usage: python3 🐍️.py <golden|bench> [--ref <git-ref>] [--side <n>] --out <dir>
Without --ref the working tree is measured; with --ref the committed sources of that revision.
"""

import argparse
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "CLAUDE.md").exists())
TERRAIN = "🧰️framework/🔨️modules/🗺️surface/🏔️terrain"
SUBSET = "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any"
SELECTION = "🧰️framework/🔨️modules/📐️geometry/⚙️engine/🎯️world-selection/🦀️.rs"

arguments = argparse.ArgumentParser()
arguments.add_argument("mode", choices=["golden", "bench", "test"])
arguments.add_argument("--ref")
arguments.add_argument("--side", type=int, default=65)
arguments.add_argument("--out", required=True)
options = arguments.parse_args()


def source(path):
    if options.ref:
        return subprocess.run(["git", "-C", str(ROOT), "show", f"{options.ref}:{path}"], check=True, capture_output=True, text=True).stdout
    return (ROOT / path).read_text(encoding="utf-8")


def between(text, start, end):
    first = text.index(start)
    return text[first : text.index(end, first)]


def item(text, start):
    first = text.index(start)
    return text[first : text.index("\n}\n", first) + 3]


def committed(path):
    return subprocess.run(["git", "-C", str(ROOT), "show", f"HEAD:{path}"], check=True, capture_output=True, text=True).stdout


def rewrite(text):
    text = text.replace(", semio_framework_value::ToValue", "")
    text = text.replace("semio_framework_surface::terrain::", "crate::terrain::").replace("semio_framework_value::", "crate::stubs::")
    text = re.sub(r"(?m)^\s*#\[(derive\(crate::stubs|value)[^\n]*\n", "", text)
    text = text.replace("(2..=65).contains(&width) && (2..=65).contains(&height)", f"(2..={options.side}).contains(&width) && (2..={options.side}).contains(&height)")
    return re.sub(r"(?m)^(//!.*)$", "", text)


terrain = committed(f"{TERRAIN}/🦀️.rs")
pick = rewrite(source(f"{TERRAIN}/🎯️pick/🦀️.rs"))
pick = pick.replace("use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};", "")
pick = re.sub(r"(?s)\n    /// 🌐 Decodes a browser ray.*?\n    \}\n", "\n", pick)
missing = rewrite(source(f"{TERRAIN}/🕳️missing-samples/🦀️.rs")).replace("(65_usize * 65)", f"(({options.side}_usize) * {options.side})").replace("<= 65 * 65", f"<= {options.side} * {options.side}")
topology = rewrite(source(f"{TERRAIN}/🔺️grid-topology/🦀️.rs"))
projection_grid = rewrite(committed(f"{TERRAIN}/📐️grid-projection/🦀️.rs"))
mesh = item(terrain, "fn build_terrain_grid_mesh").replace("[false; 65 * 65]", f"[false; {options.side} * {options.side}]") + item(terrain, "fn normalize3")
projection = item(terrain, "pub mod projection")
edit = rewrite(source(f"{SUBSET}/🧬️schema/💡️inferences/📐️elevation-edit/🦀️.rs"))
edit = edit.split("#[cfg(test)]")[0]
grade_file = source(f"{SUBSET}/✏️editor/🎮️commands/📏️grade-region/🦀️.rs")
grade_start = "fn mark_covered" if "fn mark_covered" in grade_file else "fn apply("
grade = rewrite(between(grade_file, grade_start, "/// 🧾️ Produces"))
contour_file = source(f"{SUBSET}/✏️editor/🎮️commands/📉️contours/🦀️.rs")
contours = rewrite(between(contour_file, "#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]\nstruct Endpoint", "fn generated_route"))
selection = source(SELECTION)
geometry = "".join(item(selection, name) for name in ["pub fn world_box_contains_point", "pub fn world_box_from_points", "pub fn point_in_polygon", "fn point_on_segment"])
covers = re.search(r"(?s)pub fn polygon_covers_point.*?\n    \}\n", selection).group(0)

template = (HERE / "🦀️.rs").read_text(encoding="utf-8")
for marker, value in {
    "MISSING": missing, "TOPOLOGY": topology,
    "GRID_PROJECTION": projection_grid, "MESH": mesh, "PROJECTION": projection, "PICK": pick, "EDIT": edit, "GRADE": grade,
    "CONTOURS": contours, "GEOMETRY": geometry + covers,
}.items():
    template = template.replace(f"//@{marker}@", value)
template = template.replace("SIDE: usize = 65", f"SIDE: usize = {options.side}")

def mounted(code, folder):
    return code.replace('#[path = "🧪️tests/🦀️.rs"]', f'#[path = "{ROOT / folder / "🧪️tests/🦀️.rs"}"]')


def law(path, name):
    text = source(path)
    body = between(text, f"    #[test]\n    fn {name}", "\n    }\n") + "\n    }\n"
    return re.sub(r'semio_framework_test_fixtures::fixture_text!\("\.\./\.\./([^"]+)"\)', lambda found: f'include_str!("{ROOT / SUBSET / "✏️editor" / found.group(1)}")', body)


extern = []
if options.mode == "test":
    template = template.replace(pick, mounted(pick, f"{TERRAIN}/🎯️pick")).replace(topology, mounted(topology, f"{TERRAIN}/🔺️grid-topology"))
    template = template.replace(edit, mounted(edit + '\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n', f"{SUBSET}/🧬️schema/💡️inferences/📐️elevation-edit"))
    commands = f"{SUBSET}/✏️editor/🎮️commands"
    points = between(contour_file, "    fn points(route: &DslValue)", "    #[test]")
    template = template.replace("//@GRADE_TESTS@", "#[cfg(test)]\nmod tests {\n    use super::*;\n    use serde_json::Value;\n" + law(f"{commands}/📏️grade-region/🦀️.rs", "scanline_grading_keeps_every_pinned_sample") + "}")
    template = template.replace("//@CONTOUR_TESTS@", "#[cfg(test)]\nmod tests {\n    use super::*;\n" + points + law(f"{commands}/📉️contours/🦀️.rs", "chunked_generation_keeps_every_pinned_route_at_any_budget") + "}")
    exact = 'assert_eq!(points(route), serde_json::from_value::<Vec<[f64; 2]>>(expected["points"].clone()).unwrap());'
    assert exact in template
    # The shared serde_json build may lack `float_roundtrip`, which reads a pinned number one unit in the last place off.
    template = template.replace(exact, 'let read = serde_json::from_value::<Vec<[f64; 2]>>(expected["points"].clone()).unwrap(); assert_eq!(points(route).len(), read.len()); assert!(points(route).iter().flatten().zip(read.iter().flatten()).all(|(a, b)| (a - b).abs() <= 2.0 * f64::EPSILON * a.abs()));')
    level = 'assert_eq!(route.get(ELEVATION_FIELD).and_then(DslValue::as_f64), expected[ELEVATION_FIELD].as_f64());'
    assert level in template
    template = template.replace(level, 'let (a, b) = (route.get(ELEVATION_FIELD).and_then(DslValue::as_f64).unwrap(), expected[ELEVATION_FIELD].as_f64().unwrap()); assert!((a - b).abs() <= 2.0 * f64::EPSILON * a.abs());')
    library = Path.home() / ".l"
    found = sorted(library.glob("*/x/*/m/t/p/release/deps/libserde_json-*.rlib"))
    extern = ["--test", "-L", f"dependency={found[0].parent}"]

out = Path(options.out).resolve()
out.mkdir(parents=True, exist_ok=True)
(out / "main.rs").write_text(template, encoding="utf-8")
command = ["rustc", "--edition", "2021", "-C", "opt-level=3", "-C", "debug-assertions=off", "-A", "warnings", "--crate-name", "terrain_bench", "-o", str(out / "bench"), str(out / "main.rs"), *extern]
if options.mode != "test":
    subprocess.run(command, check=True)
    subprocess.run([str(out / "bench"), options.mode, str(out)], check=True)
else:
    for candidate in found:
        if subprocess.run([*command, "--extern", f"serde_json={candidate}"], capture_output=candidate != found[-1]).returncode == 0:
            break
    else:
        raise SystemExit("no usable serde_json build")
    subprocess.run([str(out / "bench")], check=True)
