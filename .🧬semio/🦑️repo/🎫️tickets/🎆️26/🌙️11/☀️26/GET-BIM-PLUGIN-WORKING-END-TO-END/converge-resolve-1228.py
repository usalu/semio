#!/usr/bin/env python3
"""🧵️ Records the hand resolutions of converge-live-1228.py in ~/.sbct/live-merge-resolved, stamped with the inputs they were made from."""
import importlib.util, json, re
from pathlib import Path

spec = importlib.util.spec_from_file_location("converge", Path(__file__).with_name("converge-live-1228.py"))
converge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(converge)
LIVE, NEXT, RESOLVED = converge.LIVE, converge.NEXT, converge.RESOLVED

def record(path, text):
    target = RESOLVED / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(text.encode())
    Path(f"{target}.inputs").write_text(f"{converge.digest(converge.read(LIVE / path))} {converge.digest(converge.read(NEXT / path))}\n")

def lists(live, theirs, pattern):
    ours = {match.group(1): re.findall(r'"([^"]*)"', match.group(2)) for match in re.finditer(pattern, live, re.M)}
    def widen(match):
        have = re.findall(r'"([^"]*)"', match.group(2))
        extra = [item for item in ours.get(match.group(1), []) if item not in have]
        return match.group(0)[: match.start(2) - match.start(0)] + match.group(2) + "".join(f', "{item}"' for item in extra) + match.group(0)[match.end(2) - match.start(0):]
    return re.sub(pattern, widen, theirs, flags=re.M)

def packages(text):
    head, *blocks = text.split("[[package]]\n")
    found = {}
    for block in blocks:
        row = {key: value for key, value in re.findall(r'^(name|version|source) = "([^"]*)"$', block, re.M)}
        listed = re.search(r"dependencies = \[\n(.*?)\n\]", block, re.S)
        found[(row["name"], row["version"], row.get("source", ""))] = (block.rstrip("\n"), re.findall(r'"([^"]*)"', listed.group(1)) if listed else [])
    return head, found

def lock(live, base, theirs):
    head, ours = packages(live)
    _, old = packages(base)
    _, new = packages(theirs)
    keys = {key for key in set(ours) | set(new) if not (key in old and (key not in ours or key not in new))}
    blocks = []
    for key in sorted(keys):
        first, second = ours.get(key), new.get(key)
        block = (second or first)[0]
        if first and second:
            before = set(old[key][1]) if key in old else set()
            wanted = sorted((set(first[1]) | set(second[1])) - (before - set(first[1])) - (before - set(second[1])))
            listed = "dependencies = [\n" + "".join(f' "{item}",\n' for item in wanted) + "]"
            block = re.sub(r"dependencies = \[\n.*?\n\]", lambda _: listed, block, flags=re.S) if "dependencies = [" in block else (f"{block}\n{listed}" if wanted else block)
        blocks.append("[[package]]\n" + block + "\n")
    return head + "\n".join(blocks)

def chunked_lanes(live, base, theirs):
    """✂️ Keeps the feature tree's per-lane split and cuts a long lane where the live tree cuts it."""
    merged, _ = converge.merge(live.encode(), base.encode(), theirs.encode())
    text = re.sub(r"^<<<<<<< live\n.*?^=======\n(.*?)^>>>>>>> next\n", lambda match: match.group(1), merged.decode(), flags=re.S | re.M)
    body = """    if payload.is_empty() { return Ok(()); }
    let parts = if payload.len() > window_resource::WINDOW_RESOURCE_PAGE_BYTES { content_chunks(payload, window_resource::WINDOW_RESOURCE_MAX_BYTES).into_iter().map(|(_, part)| part).collect() } else { vec![payload] };
    let mut start = 0;
    for (segment, part) in parts.into_iter().enumerate() {
        if segments.len() >= resource_limit || segment >= UI_BUILT_CHILDREN_MAX {
            return Err(ui_assembly_error("scene-resource.metadata-capacity"));
        }
        let end = start + part.len();
        let owner = format!("{id}/{key}/{segment}");
        let resource = window_resource::WindowResource::new(window_id, &owner, part).ok_or_else(|| ui_assembly_error("scene-resource.size"))?;
        segments.push(SceneResourceSegment { lane: lane_index, start, end, resource });
        start = end;
    }
    Ok(())
}
"""
    result, count = re.subn(r"(^fn segment_lane\(.*\{\n)(?:.*\n)*?^\}\n", lambda match: match.group(1) + body, text, flags=re.M)
    assert count == 1 and "<<<<<<<" not in result
    return result

def owners(live, base, theirs):
    """📋️ Live's owner table plus the owners and packages the feature tree added, without what either side removed."""
    ours, old, new = (json.loads(text) for text in (live, base, theirs))
    index = lambda table: {row["manifest"]: row for row in table["owners"]}
    before, after, rows = index(old), index(new), list(ours["owners"])
    have = index(ours)
    spell = lambda item: json.dumps(item, sort_keys=True, ensure_ascii=False)
    for key, row in have.items():
        if key in after:
            known = {spell(item) for item in before.get(key, {}).get("packages", [])}
            present = {spell(item) for item in row["packages"]}
            row["packages"] += [item for item in after[key]["packages"] if spell(item) not in present | known]
    previous = None
    for row in new["owners"]:
        key = row["manifest"]
        if key not in have and key not in before:
            rows.insert(next((at + 1 for at, item in enumerate(rows) if item["manifest"] == previous), len(rows)), row)
        previous = key
    ours["owners"] = rows
    return json.dumps(ours, indent=2, ensure_ascii=False) + "\n"

def german_tests(theirs):
    return theirs.rstrip("\n") + '''

#[semio_framework_async_macros::async_test]
async fn german_wall_entry_accepts_decimal_commas_through_the_gesture_session() {
    let mut rig = Rig::plan("wall", model());
    rig.labels = &semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels::NATIVE_DE;
    assert!(rig.typed("1,5; 2,25").mutations.is_empty());
    rig.mv(10.0, 2.25);
    assert!(matches!(rig.typed("7,5").mutations.as_slice(), [ModelMutation::CreateWall(_)]));
    assert_eq!(walls_of(&rig), vec![([1.5, 2.25], [9.0, 2.25])]);
}

#[semio_framework_async_macros::async_test]
async fn german_route_and_placement_commands_accept_localized_values() {
    let german = &semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels::NATIVE_DE;
    let mut route = Rig::plan("route", model());
    route.labels = german;
    for line in ["DUCT 2,5cm X 1,5cm", "pipe 1,5mm", "z 1,25m"] {
        assert!(route.typed(line).refused.is_none(), "{line}");
    }
    let mut place = Rig::plan("component", model());
    place.labels = german;
    for line in ["ROT 22,5", "z 1,25m"] {
        assert!(place.typed(line).refused.is_none(), "{line}");
    }
}
'''

def main():
    rows = [line.split("\t") for line in (converge.OUT / "_MANIFEST.tsv").read_text().split("\n") if line]
    paths = [row[1] for row in rows if row[0] in ("conflict", "resolved")]
    base = converge.blobs("bcf017ebf0b", paths)
    for path in paths:
        live, theirs = converge.read(LIVE / path).decode(), converge.read(NEXT / path).decode()
        if path.endswith("🔌️plugin/🪟️window/🦀️.rs"):
            text = chunked_lanes(live, base.get(path, b"").decode(), theirs)
        elif path == "📋️build-owners.json":
            text = owners(live, base[path].decode(), theirs)
        elif path.endswith("Cargo.lock"):
            text = lock(live, base.get(path, b"").decode(), theirs)
        elif path.endswith("🏢️model/📦️packages/🦀️rust/Cargo.toml"):
            text = lists(live, theirs, r"^([\w-]+) = \[(.*)\]$")
        elif path.endswith("🏢️model/📦️packages/🦀️rust/📜️script.ts"):
            text = lists(live, theirs, r"(packages): \[([^\]]*)\]")
        elif path.endswith("🧵️gestures/🌀️route/🦀️.rs"):
            text = theirs.replace("rest.split(['x', '×'])", "rest.split(['x', 'X', '×'])")
            assert text != theirs
        elif path.endswith("🧵️gestures/⌨️typed/🧪️tests/🔬️unit/🦀️.rs"):
            text = german_tests(theirs)
        else:
            text = theirs
        record(path, text)
    for path in DROPPED:
        record_drop(path)
    print(len(paths), "resolutions")

FIXTURES = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🛠️gestures/"
DROPPED = [FIXTURES + "🔣️locale.json", FIXTURES + "🔣️locale.schema.json"]

def record_drop(path):
    target = Path(f"{RESOLVED / path}.drop")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(f"{converge.digest(converge.read(LIVE / path))}\n")

if __name__ == "__main__":
    main()
