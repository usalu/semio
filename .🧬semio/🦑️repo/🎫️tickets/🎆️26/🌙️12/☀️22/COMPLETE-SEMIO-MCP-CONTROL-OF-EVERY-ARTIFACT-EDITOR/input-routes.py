"""🧭️ Derives every route declared with the `Input` audience from the Rust source and names what it does for an agent; run from the repository root."""
import glob, os, re, subprocess

norm = "✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface"
read = lambda path: open(path, encoding="utf-8").read() if os.path.isfile(path) else ""
focus = read(f"{norm}/🪟️visual-windows/♿️accessibility/⌨️focus-order/🦀️.rs")
views = read(f"{norm}/🔌️shell-hooks/🎹️view-actions/🦀️.rs")
hosts = read(f"{norm}/🧰️entity-editing/🧭️host-routes/🦀️.rs")
ids = read(f"{norm}/🏷️ids-chrome-and-labels/🦀️.rs")
lanes = read(f"{norm}/🫧️live-lanes/🧵️lane-runtime/🦀️.rs")

def kebab(text):
    words = re.findall(r"[A-Za-z0-9]+", text)
    out = "".join(re.sub(r"(?<!^)(?=[A-Z])", "-", word) + "-" for word in words)
    return out.strip("-").lower().replace("--", "-")

def shortcut_id(variant, fields):
    forward = "forward" if "forward: true" in fields else "backward"
    special = {"CycleHandle": f"norm.handle.tab.{forward}", "CycleGripInEntity": f"norm.handle.cycle-grip.{forward}", "ConfirmHandle": "norm.handle.enter.normal", "CancelHandle": "norm.handle.escape.normal"}
    return special.get(variant) or f"norm.shortcut.{kebab(variant + ' ' + fields)}"

routes = []
for variant, fields in re.findall(r"s\((?:Global|Viewport|Handle), chord\([^)]*\), (\w+)(?:\s*[({]([^)}]*)[)}])?", focus):
    if variant not in ("Focus", "NudgeHandle"):
        routes.append((shortcut_id(variant, fields.replace("Region::", "")), variant))
for direction in re.findall(r'\("(Arrow\w+)", -?\d', focus):
    for step in ("fine", "normal", "large"):
        routes.append((f"norm.handle.{kebab(direction)}.{step}", "NudgeHandle"))
routes += [(value, name) for name, value in re.findall(r'pub const (TOUCH_\w+): &str = "(norm\.touch\.[^"]+)"', ids) if name != "TOUCH_FOCUS_CHECK_ID"]
routes = list(dict(routes).items())

lane_names = dict(re.findall(r'pub const (VIEW_ACTION_\w+): &str = "(\w+)"', lanes))
stepped = {variant: (lane_names[action], int(float(number))) for variant, action, number in re.findall(r"\(ShortcutAction::(\w+), (VIEW_ACTION_\w+), (-?[\d.]+)\)", views)}
touched = {name: (lane_names[action], int(float(number))) for name, action, number in re.findall(r"(TOUCH_\w+) => Some\(\((VIEW_ACTION_\w+), (-?[\d.]+)\)\)", views)}
entities = dict(re.findall(r'ShortcutAction::(\w+) => HostRoute::Entity\("(\w+)"\)', hosts))

def effect(route, variant):
    if variant in stepped or variant in touched:
        action, number = (stepped | touched)[variant]
        return f"`viewportAct` {{action: \"{action}\", number: {number}}}"
    if variant in entities:
        return f"`{entities[variant]}` with explicit collection and ids (or clip)"
    fixed = {
        "Undo": "`history_undo`", "Redo": "`history_redo`",
        "SelectAll": "`view_apply` framework verb `selectAll`", "ClearSelection": "`view_apply` framework verb `clearSelection`",
        "CycleSelection": "`view_apply` framework verb `interactionSelect` with the wanted entity id", "CycleRegion": "`view_apply` {window}",
        "NudgeHandle": "`setFields` / `setField` with the new value", "ConfirmHandle": "`setFields` / `setField` with the typed value", "CancelHandle": "nothing to cancel: an agent writes no open gesture",
        "EnterHandles": "keyboard focus only; the values are written with `setFields` / `setField`", "CycleHandle": "keyboard focus only", "CycleGripInEntity": "keyboard focus only",
        "ToggleSceneAsList": "`artifact_snapshot` returns the entities as data", "SearchCatalogue": "`capabilities_search` and the verb list of `view_get`", "Help": "`view_get` facet `verbs`",
    }
    return fixed.get(variant, "none: the model-view camera is renderer state, and no norm verb moves it")

def dispatched(variant):
    if variant in stepped or variant in touched or variant in entities:
        return "yes"
    return "no: `norm.editor.unhandled-action`"

print(f"| route ({len(routes)} norm) | runs as an app action | same effect for an agent |")
print("|---|---|---|")
for route, variant in routes:
    print(f"| `{route}` | {dispatched(variant)} | {effect(route, variant)} |")

print()
diff = subprocess.run(["git", "diff", "HEAD", "-U0", "--", "✏️s/🔌️plugins"], capture_output=True, text=True, check=True, env={**os.environ, "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.quotepath", "GIT_CONFIG_VALUE_0": "false"}).stdout
print("`Input` declarations added to plugin sources since the last commit:")
current = ""
for line in diff.splitlines():
    if line.startswith("+++ "):
        current = line[4:].strip().strip('"').removeprefix("b/")
    elif line.startswith("+"):
        for route in re.findall(r'action_audience\("(\w+)", [\w:]*CapabilityAudience::Input\)', line):
            print(f"- `{route}` in `{current}`")
energy = [path for path in glob.glob("✏️s/🔌️plugins/🔋️energy/**/*.rs", recursive=True) if "CapabilityAudience::Input" in read(path)]
print(f"Energy sources that declare an `Input` audience: {len(energy)}")
for path in energy:
    print(f"- `{path}`")
