# 🔎 Checks that the tool tables of the CAD README equal the interaction assets and that their shortcuts equal the manifest.
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[8]
PLUGIN = ROOT / "✏️s/🔌️plugins/📐️cad"
ANY = PLUGIN / "🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
MANIFEST = ANY / "✏️editor/🧭️app-manifest/🦀️.rs"
README = PLUGIN / "README.md"
EDIT = {"curve.offset", "surface.trim", "solid.offset", "solid.shell", "solid.draft", "solid.booleanUnion", "solid.booleanDifference", "solid.booleanIntersection"}
GROUP_NAMES = {"Draw": "draw", "Edit": "edit", "Transform": "transform", "Measure": "measure", "More": "more"}


def group_of(tool_id):
    if tool_id in EDIT:
        return "edit"
    family = tool_id.split(".")[0]
    if family in ("primitive", "curve", "surface", "solid", "building", "structure", "energy"):
        return "draw"
    if family in ("edit", "feature"):
        return "edit"
    if family == "transform":
        return "transform"
    if family in ("measure", "annotate"):
        return "measure"
    return "more"


def main():
    manifest = MANIFEST.read_text(encoding="utf-8")
    chords = {tool: key for key, tool in re.findall(r'keybinding_with_args\("([^"]+)", "startTool", tool_args\("([^"]+)"\)\)', manifest)}
    manifest_keys = set(re.findall(r'"((?:mod|shift|alt|escape|delete|backspace)[^"]*)"', manifest))
    assets = {}
    for path in glob.glob(str(ANY / "📚️examples/🖼️assets/🏗️modelDefinitions/*/🕹️interactions/*.json")):
        data = json.load(open(path, encoding="utf-8"))
        assets[data["id"]] = (group_of(data["id"]), data["label"]["reuse"]["en"], data["label"]["reuse"]["de"], chords.get(data["id"], "—"))
    expected = sorted((g, en, de, k) for g, en, de, k in assets.values())

    readme = README.read_text(encoding="utf-8")
    tool_rows, command_keys, failures = [], [], []
    group = None
    section = None
    for line in readme.splitlines():
        heading = re.match(r"^(#{1,5}) (.+)$", line)
        if heading:
            level, name = len(heading.group(1)), heading.group(2).split(" / ")[0].strip()
            if level == 5:
                continue
            if name == "Commands":
                section, group = "commands", None
            elif level == 3 and name in GROUP_NAMES:
                section, group = "tools", GROUP_NAMES[name]
            else:
                section, group = None, None
            continue
        row = re.match(r"^\| (.+?) \| (.+?) \| (.+?) \|$", line)
        if not row or row.group(1) in ("Tool", "Command", "---") or set(row.group(1)) <= {"-"}:
            continue
        en, de, key = row.group(1), row.group(2), row.group(3).strip("`")
        if section == "tools" and group:
            tool_rows.append((group, en, de, key))
        elif section == "commands":
            command_keys.append((en, key))

    got = sorted(tool_rows)
    if len(got) != len(expected):
        failures.append(f"tool rows: {len(got)} in README, {len(expected)} assets")
    missing = [row for row in expected if row not in got]
    extra = [row for row in got if row not in expected]
    for row in missing:
        failures.append(f"missing in README: {row}")
    for row in extra:
        failures.append(f"not an asset (or wrong group or shortcut): {row}")
    for en, key in command_keys:
        if key != "—" and key not in manifest_keys:
            failures.append(f"command key not in manifest: {en} {key}")

    print(f"assets {len(assets)}, README tool rows {len(got)}, command rows {len(command_keys)}")
    for failure in failures:
        print("FAIL", failure)
    print("PASS" if not failures else f"FAILED with {len(failures)} finding(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
