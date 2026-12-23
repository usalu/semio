"""🧊️ Writes a `repo stage` folder that shows the frozen base: every foreign file the CAD workspace needs as it is in one
commit, and the files of this ticket live.

Usage: python3 -I consistent-stage.py <stage folder outside the repository> — reads consistent-stage.json (the frozen
commit, its date and the paths that are ours; the staged list is written back), that commit and the live tree. Foreign
changes that arrive later do not move the base: a file that no longer equals the commit is staged from it.
"""
import hashlib, json, os, re, shutil, subprocess, sys, time
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
STAGE = Path(sys.argv[1]).resolve()
CONFIG = TICKET / "consistent-stage.json"
BASE = json.loads(CONFIG.read_text())
LOCK = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock"
LIMIT = 512
QUIET = 60
ALWAYS = [LOCK, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml", "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/📦️packages/🦀️rust/Cargo.toml"]
FRAMEWORK = "🧰️framework/"
WORLD = FRAMEWORK + "🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/"
ENGINE = FRAMEWORK + "🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
STAGING = ENGINE + "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/"


def git(*arguments):
    return subprocess.run(["git", "--no-optional-locks", *arguments], cwd=ROOT, capture_output=True, check=True).stdout


TREE = {path: meta.split() for meta, path in (row.split("\t", 1) for row in git("ls-tree", "-r", "-z", BASE["commit"]).decode().split("\0") if row)}


def once(text, old, new):
    if text.count(old) != 1:
        raise SystemExit(f"merge anchor matches {text.count(old)} times: {old[:120]}")
    return text.replace(old, new)

def manifest_of(text):
    """📜️ The package name, build script and target paths of a manifest, read without a TOML library."""
    name, paths = None, ["src/lib.rs", "build.rs"]
    for table, body in re.findall(r"(?m)^\[\[?([^\]\n]+)\]\]?[ \t]*\n((?:(?!\[).*\n?)*)", text):
        if table == "package":
            name = next(iter(re.findall(r'(?m)^name\s*=\s*"([^"]+)"', body)), name)
            paths += re.findall(r'(?m)^build\s*=\s*"([^"]+)"', body)
        elif table in ("lib", "test"):
            paths += re.findall(r'(?m)^path\s*=\s*"([^"]+)"', body)
    return name, paths


def closure(roots, read):
    """🕸️ Every file reachable from the roots by module declarations and literal includes, and the unreachable names."""
    seen, missing, queue = set(), set(), list(roots)
    while queue:
        source = queue.pop()
        if source in seen:
            continue
        seen.add(source)
        data = read(source)
        if data is None or not source.endswith(".rs"):
            continue
        folder, inline, attribute = os.path.dirname(source), [], None
        for line in data.decode("utf8", "replace").splitlines():
            text = line.strip()
            if text.startswith("//"):
                continue
            indent = len(line) - len(line.lstrip())
            if inline and indent == inline[-1][0] and text.startswith("}"):
                inline.pop()
            for name in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', text):
                queue.append(os.path.normpath(os.path.join(folder, name)))
            attribute = next(iter(re.findall(r'\bpath\s*=\s*"([^"]+)"', text)), attribute) if text.startswith("#[") else attribute
            declared = re.match(r"(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])", text)
            if declared is None:
                attribute = attribute if not text or text.startswith("#") else None
                continue
            name, kind = declared.groups()
            if kind == "{":
                if not text.endswith("}"):
                    inline.append((indent, attribute or name))
                attribute = None
            else:
                inner = os.path.join(folder, *(entry for _, entry in inline))
                stem = os.path.join(inner, os.path.splitext(os.path.basename(source))[0])
                options = [os.path.join(folder, attribute), os.path.join(inner, attribute), os.path.join(stem, attribute)] if attribute else [
                    os.path.join(inner, name + ".rs"), os.path.join(inner, name, "mod.rs"), os.path.join(stem, name + ".rs")]
                found = next((os.path.normpath(option) for option in options if read(os.path.normpath(option)) is not None), None)
                if found is None:
                    missing.add(f"{source}: {attribute or name}")
                else:
                    queue.append(found)
            attribute = None
    return seen, missing


def cursors(text, live):
    text = once(text, "intent: &semio_os_infinite_world_model::WorldInteractionIntent) -> Option<WorldInteractionPlan> {\n    let (kind, action_id) = match (intent.phase, intent.down) {",
                "intent: &semio_os_infinite_world_model::WorldInteractionIntent, drag: Option<(Option<[f64; 3]>, f64)>) -> Option<WorldInteractionPlan> {\n    let (kind, action_id) = match (intent.phase, intent.down) {")
    text = once(text, "    let ([x, y, z], units_per_pixel) = world3d_working_plane_pick(session, camera, &selection.engagement_plane, intent.x, intent.y)?;\n",
                "    let revision = drag.map_or(0.0, |(_, revision)| revision);\n"
                "    let ground = world3d_working_plane_pick(session, camera, &selection.engagement_plane, intent.x, intent.y);\n"
                "    let (point, units_per_pixel) = match drag {\n"
                "        None => ground.map(|(position, span)| (Some(position.map(f64::from)), span))?,\n"
                "        Some((on_axis, _)) => {\n"
                "            pointer_in_pick_rect(session, intent.x, intent.y)?;\n"
                "            (on_axis, ground.map_or(0.0, |(_, span)| span))\n"
                "        }\n"
                "    };\n"
                "    let [x, y, z] = point.unwrap_or_default();\n")
    text = once(text, "    numbers[..8].copy_from_slice(&[x.into(), y.into(), z.into(), units_per_pixel.into(), u8::from(intent.shift).into(), u8::from(intent.ctrl).into(), u8::from(intent.alt).into(), u8::from(intent.meta).into()]);\n",
                "    numbers.copy_from_slice(&[x, y, z, units_per_pixel.into(), u8::from(intent.shift).into(), u8::from(intent.ctrl).into(), u8::from(intent.alt).into(), u8::from(intent.meta).into(), u8::from(point.is_none()).into(), revision]);\n")
    text = once(text, '"pane", pane, "position", "unitsPerPixel"])?;', '"pane", pane, "position", "revision", "unitsPerPixel"])?;')
    return once(text, '    builder.begin_array(Some("position"))?;\n    for value in &action.numbers[0..3] {\n        builder.number(None, *value)?;\n    }\n',
                '    builder.number(Some("revision"), action.numbers[9])?;\n'
                '    builder.begin_array(Some("position"))?;\n'
                '    if action.numbers[8] == 0.0 {\n'
                '        for value in &action.numbers[0..3] {\n'
                '            builder.number(None, *value)?;\n'
                '        }\n'
                '    }\n')


def authority(text, live):
    return once(text, "                    self.active = plan_world3d_engagement_pointer(session_state, camera_state, selection_state, &intent).map(",
                "                    let drag = world3d_drag_axis_point(session_state, camera_state, scene_state, intent.x, intent.y);\n"
                "                    self.active = plan_world3d_engagement_pointer(session_state, camera_state, selection_state, &intent, drag).map(")


def gestures(text, live):
    return once(text, "plan_world3d_engagement_pointer(&session, &camera, &selection, &intent)", "plan_world3d_engagement_pointer(&session, &camera, &selection, &intent, None)")


def render(text, live):
    return once(text, "append_engagement_preview_lines(&state.scene, &mut line_vertices,", "append_engagement_preview_lines(&state.scene, theme, &mut line_vertices,")


def between(text, start, end):
    return text[text.index(start):text.index(end, text.index(start))]


def keyboard(text, live):
    if "fn with_line_value(" not in live:
        print("the live keyboard file no longer has the engagement keys; the committed content is staged")
        return text
    helper = between(live, "fn with_line_value(", "fn cancel_canvas_capture(")
    method_end = live.index("    pub async fn handle_keyboard_async(")
    method_start = live.rindex("\n\n", 0, live.index("    async fn handle_engagement_key(")) + 2
    text = once(text, "fn cancel_canvas_capture(", helper + "fn cancel_canvas_capture(")
    text = once(text, "    pub async fn handle_keyboard_async(", live[method_start:method_end] + "    pub async fn handle_keyboard_async(")
    return once(text, "        if content_is_editing(input.focused_id.as_deref(), false) {\n            match action {",
                "        if self.handle_engagement_key(&action, modifiers, input).await? {\n            return Ok(());\n        }\n"
                "        if content_is_editing(input.focused_id.as_deref(), false) {\n            match action {")


def pointer(text, live):
    return once(text, "use semio_renderer_wgpu_shell_prefs::{PrefsState, ", "use semio_renderer_wgpu_shell_prefs::{PrefsState, dsl_value_as_json, ")


MERGES = {
    WORLD + "🧲️cursors/🦀️.rs": cursors,
    WORLD + "🧵️interaction/⚙️authority-core/🦀️.rs": authority,
    WORLD + "🧵️interaction/🧪️tests/🖱️pointer-gestures/🦀️.rs": gestures,
    WORLD + "🎛️host/🎬️render/🦀️.rs": render,
    STAGING + "🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs": keyboard,
    ENGINE + "🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs": pointer,
}


def live_bytes(path):
    file = ROOT / path
    return file.read_bytes() if file.is_file() else None


def ours(path):
    return any(path == entry or entry.endswith("/") and path.startswith(entry) for entry in BASE["ours"])


def committed(path):
    return git("cat-file", "blob", TREE[path][2])


CACHE = {}


def frozen(path):
    """🧊️ The bytes a round builds: ours live, a hand-merged file as commit plus our change, every other file as committed."""
    if path not in CACHE:
        data = live_bytes(path)
        if path in MERGES:
            data = MERGES[path](committed(path).decode(), data.decode()).encode()
        elif not ours(path) and path in TREE and TREE[path][0].startswith("100") and (data is None or hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() != TREE[path][2]):
            data = committed(path)
        CACHE[path] = data
    return CACHE[path]


def lock_blocks(text):
    head, *blocks = text.split("[[package]]\n")
    return head, {(block.split('"')[1], block.split('"')[3]): block.rstrip("\n") for block in blocks}


def crates(lock):
    """📦️ The manifests (with those above them) and source roots of the packages the lock builds from this repository."""
    wanted = {name for (name, _), block in lock_blocks(lock.decode())[1].items() if "\nsource = " not in block}
    listed = set(git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*Cargo.toml").decode().split("\0"))
    for name in sorted(listed | {path for path in TREE if path.endswith("/Cargo.toml")}):
        data = frozen(name) if name and not name.startswith(".🧬semio/") else None
        if data is None:
            continue
        package, paths = manifest_of(data.decode())
        if package not in wanted:
            continue
        folder = os.path.dirname(name)
        parent = folder
        while parent:
            yield os.path.join(parent, "Cargo.toml")
            parent = os.path.dirname(parent)
        yield name
        for path in paths:
            source = os.path.normpath(os.path.join(folder, path))
            if frozen(source) is not None:
                yield source


def web():
    """🌐️ The foreign TypeScript, JSON and CSS files of the CAD playground bundle, staged on the same frozen commit."""
    listed = json.loads((TICKET / "web-stage.json").read_text())
    if listed["commit"] != BASE["commit"]:
        raise SystemExit("web-stage.json names another frozen commit")
    return set(listed["staged"])


def main():
    while True:
        CACHE.clear()
        lock = live_bytes(LOCK)
        needed, missing = closure(sorted(set(crates(lock))), frozen)
        fresh = [path for path in needed | set(MERGES) if (ours(path) or path in MERGES) and (ROOT / path).is_file() and time.time() - (ROOT / path).stat().st_mtime < QUIET]
        if not fresh:
            break
        print(f"waiting: {len(fresh)} of our files changed in the last {QUIET} s, for example {sorted(fresh)[0]}", flush=True)
        time.sleep(QUIET // 4)
    print("\n".join(sorted(missing)) or "no module is missing on the frozen base")
    staged = {path: data for path in sorted(needed | set(MERGES) | set(ALWAYS) | web()) if (data := frozen(path)) is not None and (path in ALWAYS or data != live_bytes(path))}
    if len(staged) > LIMIT:
        raise SystemExit(f"{len(staged)} files exceed the stage limit of {LIMIT}")
    shutil.rmtree(STAGE, ignore_errors=True)
    bases = {}
    for path, data in staged.items():
        target = STAGE / "tree" / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        live = live_bytes(path)
        bases[path] = None if live is None else hashlib.sha256(live).hexdigest()
    stage = {"version": 1, "id": "st", "lane": "agent", "title": "frozen base", "bases": bases, "deletes": []}
    (STAGE / "stage.json").write_text(json.dumps(stage, ensure_ascii=False, indent=1))
    CONFIG.write_text(json.dumps({**BASE, "staged": list(staged)}, ensure_ascii=False, indent=1))
    print(f"staged {len(staged)} files of {len(needed)} needed")


main()
