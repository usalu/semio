/** 🧪️ Browser acceptance run for every tool of the CAD editor against an already running playground; see cad-tools-acceptance.md. */
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const here = import.meta.dirname;
const root = (() => {
  for (let dir = here; dir !== dirname(dir); dir = dirname(dir)) if (existsSync(join(dir, "✏️s")) && existsSync(join(dir, "package.json"))) return dir;
  throw new Error("repository root not found above the ticket folder");
})();
const cad = join(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any");
const editor = join(cad, "✏️editor");
const assets = join(cad, "📚️examples/🖼️assets/🏗️modelDefinitions");
const output = join(here, "🗑️generated", "cad-tools-acceptance");
const json = path => JSON.parse(readFileSync(path, "utf8"));

const args = process.argv.slice(2);
const flag = name => args.includes(`--${name}`);
const option = (name, fallback) => (args.indexOf(`--${name}`) >= 0 ? args[args.indexOf(`--${name}`) + 1] : fallback);
const options = name => args.flatMap((arg, index) => (arg === `--${name}` ? [args[index + 1]] : []));
const settings = {
  dryRun: flag("dry-run"),
  smoke: flag("smoke"),
  headed: flag("headed"),
  channel: option("channel"),
  only: options("only"),
  origin: option("origin", process.env.SEMIO_PROBE_URL),
  locales: option("locales", flag("smoke") ? "en" : "en,de").split(","),
  phases: option("phases", "tools,runs,speed").split(","),
  moves: Number(option("moves", "60")),
  latencyBudget: Number(option("latency-budget", "33")),
  frameBudget: Number(option("frame-budget", "17")),
  failAbove: Number(option("fail-above", "100")),
};

//#region 🔖️Plan
/** 📚️ Every interaction asset with its model definition, the pane definition that presents it and its start key. */
function readTools() {
  const snapshot = readFileSync(join(cad, "🧬️schema/📸️snapshot/🦀️.rs"), "utf8");
  const kit = readFileSync(join(editor, "🧰️kit/🦀️.rs"), "utf8");
  const suffixes = Object.fromEntries([...kit.matchAll(/CadPaneId::(\w+) => "([a-z-]+)",/g)].map(match => [match[1], match[2]]));
  const panes = Object.fromEntries([...snapshot.matchAll(/Self::(\w+) => "((?:spatial|aec)\.[a-z.]+)"/g)].map(match => [match[2], suffixes[match[1]]]));
  const registered = new Map();
  for (const entry of readdirSync(join(editor, "🗂️catalog"))) {
    for (const match of readFileSync(join(editor, "🗂️catalog", entry, "🦀️.rs"), "utf8").matchAll(/\("([a-z.]+)",\s*include_str!\("[^"]*?🏗️modelDefinitions\/([^"]*?🕹️interactions\/[^"]+\.json)"\)\)/g)) registered.set(match[2], match[1]);
  }
  const presented = {};
  for (const folder of readdirSync(assets)) {
    const manifest = readdirSync(join(assets, folder)).find(name => name.endsWith("modelDefinition.json"));
    const definition = manifest && json(join(assets, folder, manifest));
    if (definition?.presentedBy) presented[definition.id ?? definition.modelDefinitionId ?? definition.name] = definition.presentedBy;
  }
  return readdirSync(assets)
    .flatMap(folder => (existsSync(join(assets, folder, "🕹️interactions")) ? readdirSync(join(assets, folder, "🕹️interactions")).filter(name => name.endsWith(".json")).map(name => `${folder}/🕹️interactions/${name}`) : []))
    .sort()
    .map(file => {
      const spec = json(join(assets, file));
      const model = registered.get(file) ?? null;
      return { id: spec.id, key: spec.key, label: spec.label, path: join(assets, file), model, pane: panes[model] ?? panes[presented[model]] ?? null };
    });
}

const findTool = (tools, name) => tools.find(tool => tool.id === name) ?? tools.find(tool => tool.id.endsWith(`.${name}`));
const selected = tool => !settings.only.length || settings.only.some(only => tool.id === only || tool.id.endsWith(`.${only}`));

const move = (x, y, z = 0) => ["pointer.move", [x, y, z]];
const down = (x, y, z = 0) => ["pointer.down", [x, y, z]];
const key = name => ({ event: "key", key: name });
const typed = value => ({ event: "type", value });
const enter = ["confirm"];
const pick = (...targets) => ["selection.changed", { targets }];

const box = (id, x, y, w = 2, d = 2, h = 2) => ({ object: { id, typology: "spatial.shape.solid", origin: [x, y, 0], extent: [w, d, h] }, tool: "primitive.box", events: [down(x, y), down(x + w, y + d), typed(h), enter, enter], at: [x + w * 0.25, y + d * 0.25, h] });
const curve = (id, tool, points, finish = [enter]) => ({ object: { id, typology: `spatial.shape.${tool}`, points }, tool, events: [...points.map(point => down(...point)), ...finish], at: points[0].map((value, axis) => (value + points[1][axis]) / 2) });
const column = (id, x, y) => ({ object: { id, typology: "building.building.column", origin: [x - 0.15, y - 0.15, 0], extent: [0.3, 0.3, 3] }, tool: "placeColumn", events: [["set.width", 0.3], ["set.depth", 0.3], ["set.height", 3], down(x, y)], at: [x, y, 3] });
const square = (id, x, y, size, z = 0) => curve(id, "curve.polyline", [[x, y, z], [x + size, y, z], [x + size, y + size, z], [x, y + size, z], [x, y, z]]);
const buildingWall = { object: { id: "wall-1", typology: "building.building.wall", origin: [0, -0.1, 0], extent: [5, 0.2, 2.7] }, tool: "placeWall", events: [down(0, 0), move(5, 0), down(5, 0), key("f")] };
const energyWall = { object: { id: "wall-1", typology: "energy.energy.externalwall", origin: [0, -0.1, 0], extent: [10, 0.2, 2.8] }, tool: "constructExternalWall", events: [down(0, 0), move(10, 0), down(10, 0), typed(2.8), enter, enter, enter] };
const line = (id, a, b) => curve(id, "curve.line", [a, b], []);
const faceOfA = { id: "box-a.face.0", kind: "face", area: 6, min: [0, 0, 2], max: [3, 2, 2], normal: [0, 0, 1] };
const faceOfB = { id: "box-b.face.0", kind: "face", min: [1, -1, 0], max: [1, 3, 3], normal: [-1, 0, 0] };
const vertex = (id, point) => ({ id, kind: "vertex", point, min: point, max: point });
const bounds = (min, max) => ({ min, max });

/** 🎬️ Committed runs; `script` reuses a file of interaction-scripts, `build` creates its scene objects through the UI first, `bbox` states the geometry where the commit names none. */
const runs = [
  { name: "wall-closed", tool: "placeWall", events: [move(0, 0), down(0, 0), move(5, 0), down(5, 0), move(5, 4), down(5, 4), move(0, 4), down(0, 4), key("c")] },
  { name: "door", tool: "placeDoor", script: "building-linear-door-full", build: [buildingWall] },
  { name: "window", tool: "placeWindow", script: "building-linear-window-full", build: [buildingWall] },
  { name: "slab", tool: "placeSlab", script: "building-area-slab-full" },
  { name: "roof", tool: "placeRoof", script: "building-area-roof-gable" },
  { name: "stair", tool: "placeStair", script: "building-area-stair-straight" },
  { name: "column-grid", tool: "placeColumn", script: "building-area-column-grid" },
  { name: "ceiling", tool: "placeCeiling", script: "building-area-ceiling-full" },
  { name: "foundation", tool: "placeFoundation", script: "building-area-foundation-pad" },
  { name: "concrete-wall", tool: "placeConcreteWall", script: "building-area-concrete-wall-full" },
  { name: "mushroom-column", tool: "placeMushroomColumn", script: "building-area-mushroom-full" },
  { name: "beam", tool: "placeBeam", script: "building-linear-beam-full", build: [column("column-a", 0, 0), column("column-b", 6, 0)] },
  { name: "railing", tool: "placeRailing", script: "building-linear-railing-full" },
  { name: "box", tool: "primitive.box", script: "shape-draw-box", bbox: null },
  { name: "cylinder", tool: "solid.cylinder", script: "shape-draw-cylinder", bbox: bounds([-1, -1, 0], [1, 1, 2.5]) },
  { name: "curve", tool: "curve.interpolateCurve", script: "shape-draw-interpolateCurve", tolerance: 0.6 },
  { name: "circle", tool: "curve.circle", script: "shape-draw-circle", bbox: bounds([-1.5, -1.5, 0], [3.5, 3.5, 0]) },
  { name: "arc", tool: "curve.arc", script: "shape-draw-arc", bbox: bounds([0, -2, 0], [2, 0, 0]) },
  { name: "polyline", tool: "curve.polyline", script: "shape-draw-polyline" },
  { name: "line", tool: "curve.line", script: "shape-draw-line" },
  { name: "plane", tool: "surface.plane", script: "shape-draw-plane", bbox: bounds([0, 0, 0], [4, 2.5, 0]) },
  { name: "sphere", tool: "solid.sphere", script: "shape-draw-sphere", bbox: bounds([-1.5, -1.5, -1.5], [1.5, 1.5, 1.5]) },
  { name: "loft", tool: "surface.loft", build: [square("w-sq1", 0, 0, 4), square("w-sq2", 1, 1, 2, 3)], events: [pick("w-sq1", "w-sq2"), enter, enter, enter], bbox: bounds([0, 0, 0], [4, 4, 3]) },
  { name: "extrude-height", tool: "surface.extrudeCrv", build: [square("w-sq1", 0, 0, 4)], events: [pick("w-sq1"), enter, move(0, 0, 2), down(0, 0, 2)], bbox: bounds([0, 0, 0], [4, 4, 2]) },
  { name: "fillet", tool: "edit.fillet", build: [line("c-1", [0, 0, 0], [3, 0, 0]), line("c-2", [0, 0, 0], [0, 2, 0])], events: [pick("c-1"), pick("c-2"), typed(0.5), enter], bbox: bounds([0, 0, 0], [3, 2, 0]) },
  { name: "chamfer", tool: "edit.chamfer", build: [line("c-1", [0, 0, 0], [3, 0, 0]), line("c-2", [0, 0, 0], [0, 2, 0])], events: [pick("c-1"), pick("c-2"), typed(0.5), enter], bbox: bounds([0, 0, 0], [3, 2, 0]) },
  { name: "union", tool: "solid.booleanUnion", build: [box("box-a", 0, 0), box("box-b", 1, 1)], events: [pick("box-a", "box-b"), enter], picks: { "box-b": [2.5, 2.5, 2] }, bbox: bounds([0, 0, 0], [3, 3, 2]) },
  { name: "difference", tool: "solid.booleanDifference", build: [box("box-a", 0, 0), box("box-b", 1, 1)], events: [pick("box-a"), enter, pick("box-b"), enter], picks: { "box-b": [2.5, 2.5, 2] }, bbox: bounds([0, 0, 0], [2, 2, 2]) },
  { name: "intersection", tool: "solid.booleanIntersection", build: [box("box-a", 0, 0), box("box-b", 1, 1)], events: [pick("box-a"), enter, pick("box-b"), enter], picks: { "box-b": [2.5, 2.5, 2] }, bbox: bounds([1, 1, 0], [2, 2, 2]) },
  { name: "split-face", tool: "edit.split", build: [box("box-a", 0, 0), box("box-b", 1, -1, 2, 4, 3)], events: [pick("box-a"), enter, pick(faceOfB), enter], picks: { "box-b.face.0": [1, 1, 2.5] }, bbox: bounds([0, 0, 0], [2, 2, 2]) },
  { name: "face-area", tool: "measure.area", build: [box("box-a", 0, 0, 3, 2, 2)], events: [pick(faceOfA), enter], picks: { "box-a.face.0": [1.5, 1, 2] }, measure: 6 },
  { name: "vertex-distance", tool: "measure.distance", build: [box("box-a", 0, 0), box("box-b", 3, 4)], events: [pick(vertex("box-a.vertex.0", [0, 0, 2])), pick(vertex("box-b.vertex.0", [3, 4, 2])), enter], picks: { "box-a.vertex.0": [0, 0, 2], "box-b.vertex.0": [3, 4, 2] }, measure: 5 },
  { name: "volume", tool: "measure.volume", build: [box("box-a", 0, 0)], events: [pick("box-a"), enter], measure: 8 },
  { name: "move", tool: "transform.move", build: [box("box-a", 0, 0)], events: [pick("box-a"), enter, down(0, 0), move(3, 1), down(3, 1)], bbox: bounds([3, 1, 0], [5, 3, 2]) },
  { name: "copy", tool: "transform.copy", build: [box("box-a", 0, 0)], events: [pick("box-a"), enter, down(0, 0), move(3, 0), down(3, 0)], bbox: bounds([3, 0, 0], [5, 2, 2]) },
  { name: "rotate", tool: "transform.rotate", build: [box("box-a", 0, 0)], events: [pick("box-a"), enter, down(0, 0), down(2, 0), move(0, 2), down(0, 2)], bbox: bounds([-2, 0, 0], [0, 2, 2]) },
  { name: "mirror", tool: "transform.mirror", build: [box("box-a", 0, 0)], events: [pick("box-a"), enter, down(3, 0), move(3, 2), down(3, 2)], bbox: bounds([4, 0, 0], [6, 2, 2]) },
  { name: "fem-line", tool: "constructLineElement", script: "energy-structure-line-full" },
  { name: "fem-surface", tool: "constructSurfaceElement", script: "energy-structure-surface-full" },
  { name: "energy-hull", tool: "constructHull", script: "energy-structure-hull-full" },
  { name: "energy-windows", tool: "constructWindows", script: "energy-structure-windows-full", build: [energyWall] },
  { name: "reinforced-column", tool: "constructReinforcedConcreteColumn", script: "energy-structure-column-full" },
];
const required = ["wall-closed", "door", "window", "slab", "roof", "stair", "column-grid", "box", "cylinder", "curve", "loft", "extrude-height", "fillet", "union", "split-face", "face-area", "vertex-distance", "fem-line"];
const smokeRuns = [
  { name: "smoke-wall", tool: "placeWall", events: [down(0, 0), move(5, 0), down(5, 0), key("f")] },
  { name: "smoke-door", tool: "placeDoor", build: [buildingWall], events: [move(2.5, 0), down(2.5, 0), move(2.5, 1), down(2.5, 1)] },
  { name: "smoke-box", tool: "primitive.box", events: [down(0, 0), down(2, 2), typed(2), enter, enter] },
];
const eventsOf = run => run.events ?? json(join(here, "interaction-scripts", `${run.script}.json`));
//#endregion 🔖️Plan

//#region 🔖️Oracle
const ORACLE = String.raw`
import importlib.util, json, pathlib, sys
request = json.load(sys.stdin)
loader = importlib.util.spec_from_file_location("sim", request["simulator"])
sim = importlib.util.module_from_spec(loader)
loader.loader.exec_module(sim)

def state_of_session(session):
    return sim.state_of(session.spec, session.state) or {}

def look(session):
    state = state_of_session(session)
    prompt = (state.get("selection") or {}).get("prompt")
    live = {}
    for source, item in sim.display(session.spec, session.state, session.context):
        if not item:
            continue
        if item["kind"] == "label" and source.get("role") == "prompt" and not source.get("values"):
            prompt = prompt or source.get("text")
        elif item["kind"] in ("readout", "dimension", "angle", "label"):
            live[item["id"]] = item
    texts = {lang: [prompt[term][lang] for term in ("native", "reuse") if lang in prompt.get(term, {})] if prompt else [session.state.replace("_", " ")] for lang in ("en", "de")}
    keys = [{"key": t["key"], "event": h["event"], **{lang: [t["label"][term][lang] for term in ("native", "reuse")] for lang in ("en", "de")}} for h in state.get("on", []) for t in h.get("transitions", []) if t.get("key") and t.get("label") and t["key"] != "RightClick"]
    return {"state": session.state, "prompt": texts, "keys": keys, "live": bool(live), "liveValue": json.dumps(live, sort_keys=True, default=str)}

def commit_of(session):
    action = session.spec["commit"]["operation"]["action"]
    params = session.commit_params()
    out = {"action": action, "params": params, "refused": False, "parts": None, "host": None}
    if action in ("construct.parts", "construct.hosted"):
        parts = sim.box_parts(params.get("parts"))
        if parts and params.get("height") is not None:
            parts = sim.raised(parts, params["height"])
        out["parts"] = [sim.part_corners(part) for part in parts or []]
        out["host"] = params.get("hostId") if action == "construct.hosted" else None
        out["refused"] = action == "construct.parts" and parts is None
    else:
        resolved, refused = sim.commit_parameters(action, params, session.scene)
        out["params"], out["refused"] = resolved or params, bool(refused)
    return out

def run(job):
    spec = json.loads(pathlib.Path(job["spec"]).read_text(encoding="utf8"))
    scene = {"grid": 1.0, "objects": job.get("objects", [])}
    session = sim.Session(spec, scene, sim.load_registry(job["spec"]))
    if any(h["event"] == "start" for h in state_of_session(session).get("on", [])):
        session.apply("start")
    out = {"start": look(session), "steps": [], "commits": 0}
    for row in job["events"]:
        event, payload, extra = sim.parse_step(row)
        axis = sim.drag_axis(session.spec, session.state, session.context)
        step = {"event": event, "payload": payload, "axis": axis, "key": None, "bare": False, "commit": None}
        if event == "start":
            session.state, session.context = session.spec["machine"]["initial"], {}
            session.apply("start")
            step.update(handled=True, after=look(session))
            out["steps"].append(step)
            continue
        handlers = state_of_session(session).get("on", [])
        key_of = lambda name: next((t["key"] for h in handlers if h["event"] == name for t in h.get("transitions", []) if t.get("key")), None)
        if event == "key":
            step["key"] = extra.get("key", payload)
            find = lambda wanted: next((h for h in handlers if any(t.get("key") == wanted for t in h.get("transitions", []))), None)
            handler = find(step["key"]) or find(sim.KEY_ALIASES.get(step["key"]))
            event, payload = handler["event"] if handler else "key " + step["key"], None
        elif event == "type":
            step["bare"], step["payload"] = True, extra.get("value", payload)
            event, payload = session.numeric_event() or "none", step["payload"]
        elif event.startswith("set."):
            step["bare"] = session.numeric_event() == event
        elif not event.startswith("pointer.") and event != "selection.changed":
            step["key"] = key_of(event) or ("f" if event == "confirm" else None)
        if event.startswith("set.") and not step["bare"]:
            step["named"] = True
            step["arm"] = next((t["key"] for h in handlers if h["event"] == event for t in h.get("transitions", []) if t.get("key")), None)
        elif not step["bare"] and not step["key"] and event not in ("selection.changed", "contextmenu") and not event.startswith(("pointer.", "set.")):
            own = lambda h: [{k: v for k, v in t.items() if k != "key"} for t in h.get("transitions", [])]
            same = [h for h in handlers if h["event"] == event]
            step["named"] = True
            step["keyed"] = next((t["key"] for h in handlers if same and own(h) == own(same[0]) for t in h.get("transitions", []) if t.get("key")), None)
        if event == "selection.changed":
            records = []
            for target in payload.get("targets", []):
                found = next((o for o in scene["objects"] if o["id"] == target), None) if isinstance(target, str) else None
                records.append(sim.selection_record(found) if found else target)
            payload = {**payload, "targets": records}
        step["event"] = event
        step["handled"] = session.apply(event, payload)
        while session.can_commit():
            step["commit"] = commit_of(session)
            if not session.frames:
                break
            session.return_from_call()
        step["after"] = look(session)
        out["steps"].append(step)
        if step["commit"]:
            out["commits"] += 0 if step["commit"]["refused"] else 1
            if not session.repeats_after_commit():
                break
            session.restart()
            step["after"] = look(session)
    out["final"] = session.state
    return out

json.dump([run(job) for job in request["jobs"]], sys.stdout, default=str)
`;

/** 🔮️ Runs jobs `{spec, events, objects}` through simulate-interaction.py and returns states, prompts, keys and commits per step. */
function simulate(jobs) {
  const input = JSON.stringify({ simulator: join(here, "simulate-interaction.py"), jobs });
  for (const python of ["python3", "python"]) {
    try {
      return JSON.parse(execFileSync(python, ["-I", "-c", ORACLE], { input, encoding: "utf8", maxBuffer: 1 << 28 }));
    } catch (error) {
      if (error.code !== "ENOENT") throw new Error(`simulator failed: ${String(error.stderr || error.message).slice(-600)}`);
    }
  }
  throw new Error("no python interpreter found");
}

const vectors = points => ({ min: [0, 1, 2].map(axis => Math.min(...points.map(point => point[axis]))), max: [0, 1, 2].map(axis => Math.max(...points.map(point => point[axis]))) });
const offsetBox = (box, by) => ({ min: box.min.map((value, axis) => value + by[axis]), max: box.max.map((value, axis) => value + by[axis]) });
const corners = object => [0, 1].flatMap(x => [0, 1].flatMap(y => [0, 1].map(z => [object.origin[0] + x * object.extent[0], object.origin[1] + y * object.extent[1], object.origin[2] + z * object.extent[2]])));

/** 📐️ The geometry a run must produce according to the simulator: bounding box and, for parts, the number of new objects. */
function expectation(run, simulation) {
  const commits = simulation.steps.map(step => step.commit).filter(commit => commit && !commit.refused);
  if (run.measure !== undefined) return { commits: commits.length, measure: run.measure };
  const points = [];
  let parts = 0;
  for (const commit of commits) {
    if (commit.parts) {
      parts += commit.parts.length;
      points.push(...commit.parts.flat());
      const host = run.build?.find(builder => builder.object.id === commit.host);
      if (host) points.push(...corners(host.object));
    } else if (commit.action === "primitive.createBoxFromCorners") points.push(commit.params.cornerA, commit.params.cornerB, [commit.params.cornerA[0], commit.params.cornerA[1], commit.params.cornerA[2] + commit.params.height]);
    else if (commit.params.points) points.push(...commit.params.points);
    else if (commit.params.p0) points.push(commit.params.p0, commit.params.p1);
  }
  const box = run.bbox ?? (points.length ? vectors(points) : null);
  return { commits: commits.length, parts: parts || null, box, tolerance: run.tolerance ?? 0.05 };
}

const jobOf = (tools, run) => ({ spec: findTool(tools, run.tool).path, events: eventsOf(run), objects: (run.build ?? []).map(builder => builder.object) });
//#endregion 🔖️Oracle

//#region 🔖️DryRun
/** 🧾️ Validates assets, reachability, start keys, texts, scripts, committed plans against the simulator and the selectors against the sources, without a browser. */
function dryRun(tools) {
  const problems = [];
  if (tools.length !== 63) problems.push(`expected 63 tools, found ${tools.length}`);
  for (const tool of tools) {
    if (!tool.pane) problems.push(`${tool.id}: no pane presents ${tool.model}`);
    if (!tool.key) problems.push(`${tool.id}: no start key`);
    for (const locale of ["en", "de"]) if (!(tool.label?.native?.[locale] ?? tool.label?.reuse?.[locale])) problems.push(`${tool.id}: no ${locale} label`);
    const twin = tools.find(other => other !== tool && other.pane === tool.pane && other.key?.toLowerCase() === tool.key?.toLowerCase());
    if (twin) problems.push(`${tool.id}: start key "${tool.key}" also starts ${twin.id} in pane ${tool.pane}`);
  }
  const infos = simulate(tools.map(tool => ({ spec: tool.path, events: [move(0, 0), move(3, 2)] })));
  for (const [index, info] of infos.entries()) for (const locale of ["en", "de"]) if (!info.start.prompt[locale].length) problems.push(`${tools[index].id}: no ${locale} prompt`);
  const plan = [];
  const gaps = (name, simulation) => {
    for (const step of simulation.steps) if (step.keyed) problems.push(`${name}: ${step.event} would be typed by name although key "${step.keyed}" does the same`);
    return [...new Set(simulation.steps.filter(step => step.named).map(step => step.event))];
  };
  for (const run of [...runs, ...smokeRuns]) {
    if (!findTool(tools, run.tool)) {
      problems.push(`run ${run.name}: no tool ${run.tool}`);
      continue;
    }
    if (run.script && !existsSync(join(here, "interaction-scripts", `${run.script}.json`))) {
      problems.push(`run ${run.name}: script ${run.script} is missing`);
      continue;
    }
    const [simulation] = simulate([jobOf(tools, run)]);
    const expected = expectation(run, simulation);
    plan.push({ typedByName: gaps(run.name, simulation), keyThenNumber: simulation.steps.filter(step => step.arm).map(step => `${step.arm} then ${step.event}`), run: run.name, events: simulation.steps.length, commits: expected.commits, parts: expected.parts ?? undefined, box: expected.box ?? undefined, measure: expected.measure });
    if (!expected.commits) problems.push(`run ${run.name}: the simulator does not commit (ends in ${simulation.final})`);
    if (run.measure === undefined && !expected.box) problems.push(`run ${run.name}: no expected geometry`);
    for (const builder of run.build ?? []) {
      const [built] = simulate([jobOf(tools, builder)]);
      gaps(`run ${run.name} scene ${builder.object.id}`, built);
      if (!built.commits) problems.push(`run ${run.name}: scene object ${builder.object.id} is not committed by ${builder.tool} (ends in ${built.final})`);
    }
  }
  for (const builder of [longWall, opening(0), opening(39)]) {
    const [built] = simulate([jobOf(tools, builder)]);
    gaps(`speed scene ${builder.object.id}`, built);
    if (!built.commits) problems.push(`speed scene object ${builder.object.id} is not committed by ${builder.tool}`);
  }
  if (!json(findTool(tools, "placeWall").path).display.states.find(state => state.state === "first_point")?.items.some(item => item.kind === "snap" && item.id === "snap")) problems.push("the control check needs the snap marker of the first wall state");
  if (runs.length < 25) problems.push(`only ${runs.length} committed runs`);
  for (const name of required) if (!runs.some(run => run.name === name)) problems.push(`required run ${name} is missing`);
  for (const id of settings.only) if (!findTool(tools, id)) problems.push(`--only ${id}: unknown tool`);
  const ui = "🧰️framework/🔨️modules/🖱️ui/🧱️elements";
  const world = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";
  const selectors = [
    [`${ui}/🎮️Engagement/🟦️.tsx`, ['data-slot="engagement-step-heading"', 'data-slot="engagement-status-item"', "data-session-active"]],
    [`${ui}/🔍️WindowSearch/🟦️.tsx`, ['data-slot="search-possibles-toggle"', 'data-slot="search-autocomplete"']],
    [`${ui}/🪟️Window/🟦️.tsx`, ['overlaySlot="window-search-overlay"', 'overlaySlot="window-engagement-overlay"', 'data-slot="window-body"']],
    [`${world}/🟦️.tsx`, ["data-surface-id", "data-meshes-json", "data-instances-json", "data-viewport-camera-json", "data-engagement-viewport", "data-engagement-preview-json", 'data-slot="tool-pick-refusal"']],
    [`${world}/📏️modelling/🟦️.tsx`, ['data-slot="world-annotation-list"', 'data-slot="world-annotation-geometry"', "data-annotation-id={item.id}"]],
    ["✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs", ['"cad-keys"', '"cad-value-{}"', '"toolPick"']],
  ];
  for (const [file, needles] of selectors) for (const needle of needles) if (!readFileSync(join(root, file), "utf8").includes(needle)) problems.push(`selector gone: ${needle} in ${file}`);
  for (const module of ["playwright", "three"]) if (!existsSync(join(root, "node_modules", module))) problems.push(`${module} is not installed`);
  const panes = Object.fromEntries([...new Set(tools.map(tool => tool.pane))].map(pane => [pane ?? "unreachable", tools.filter(tool => tool.pane === pane).length]));
  mkdirSync(output, { recursive: true });
  writeFileSync(join(output, "dry-run.json"), JSON.stringify({ tools: tools.length, panes, plan, problems }, null, 2));
  console.log(JSON.stringify({ tools: tools.length, panes, runs: plan.length, required: required.length, typedByName: [...new Set(plan.flatMap(entry => entry.typedByName))].sort(), keyThenNumber: plan.filter(entry => entry.keyThenNumber.length).map(entry => `${entry.run}: ${entry.keyThenNumber.join(", ")}`), problems }, null, 2));
  process.exitCode = problems.length ? 1 : 0;
}
//#endregion 🔖️DryRun

//#region 🔖️Report
const report = { origin: null, startedAt: new Date().toISOString(), rows: [], speed: [], problems: [] };
const events = [];

/** 📝️ Writes the JSON and markdown result; called after every row so an aborted run keeps its evidence. */
function write() {
  mkdirSync(output, { recursive: true });
  writeFileSync(join(output, "result.json"), JSON.stringify({ ...report, events }, null, 2));
  const cell = value => String(value ?? "").replaceAll("|", "\\|").replaceAll("\n", " ").slice(0, 600);
  const triple = row => (row ? `${row.p50 ?? "-"} / ${row.p95 ?? "-"} / ${row.max ?? "-"}` : "not observable");
  const findings = [...new Set(report.rows.flatMap(row => (row.findings ?? []).map(finding => `${row.name} (${row.locale}): ${finding}`)))];
  const all = [...report.rows, ...report.speed];
  const count = status => all.filter(row => row.status === status).length;
  const causes = ["editor", "unclear", "script"].map(cause => `${cause} ${all.filter(row => row.cause === cause).length}`).join(", ");
  writeFileSync(join(output, "result.md"), [
    "# CAD tools acceptance", "", `Started ${report.startedAt} against ${report.origin} with ${report.browser ?? "no browser"}.`, "", `passed ${count("passed")}, too slow ${count("too slow")}, failed ${count("failed")}, not run ${count("not run")}. Causes: ${causes}.`, "",
    "Cause: `editor` the app showed something else than specified, read through a verified channel; `script` this harness could not drive or read it; `unclear` either is possible.", "",
    "| phase | name | locale | status | cause | evidence |", "|---|---|---|---|---|---|", ...report.rows.map(row => `| ${row.phase} | ${row.name} | ${row.locale} | ${row.status} | ${row.cause ?? ""} | ${cell(row.reason)} |`), "",
    "## Speed (ms, p50 / p95 / max)", "", `Passed: p95 update at most ${settings.latencyBudget} ms and p95 frame at most ${settings.frameBudget} ms; too slow up to ${settings.failAbove} ms; failed above, or when the display does not update.`, "",
    "| tool | scene | objects | status | cause | pointer move to display | frame time | input handling | plugin | transfer and waiting | rendering | answered | evidence |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|",
    ...report.speed.map(row => `| ${row.name} | ${row.scene} | ${row.objects ?? "-"} | ${row.status} | ${row.cause ?? ""} | ${triple(row.latency)} | ${triple(row.frame)} | ${triple(row.parts?.host)} | ${triple(row.parts?.plugin)} | ${triple(row.parts?.transfer)} | ${triple(row.parts?.render)} | ${row.answered ?? 0}/${row.moves ?? 0} | ${cell(row.reason)} |`), "",
    "## Findings", "", ...(findings.length ? findings.map(finding => `- ${finding}`) : ["None recorded."]), "",
    "## Errors", "", `${events.length} console errors, page errors and failed requests (result.json).`, "", ...events.slice(0, 20).map(event => `- ${event.type}: ${cell(event.text)}`), ...report.problems.map(problem => `- ${problem}`), "",
  ].join("\n"));
}

/** 🕵️ Who a failed check speaks against: the editor only when what it showed was read through a working channel. */
function causeOf(check, value, row) {
  if (["errors", "escape", "documentUnchanged", "undoInOneStep", "objectCount"].includes(check)) return "editor";
  if (["startByKey", "prompt", "keys"].includes(check)) return row.traits?.read ? "editor" : "unclear";
  if (check === "liveValues") return row.traits?.seenLive ? "editor" : "unclear";
  if (check === "steps") return row.traits?.picks || !row.traits?.read ? "unclear" : "editor";
  if (check === "result") return row.traits?.picks || row.traits?.handDerived || row.traits?.orbits ? "unclear" : "editor";
  return "unclear";
}

/** 💥️ Who a thrown error speaks against. */
const causeOfError = error => (error instanceof NotRun || ["TypeError", "ReferenceError", "SyntaxError", "RangeError"].includes(error?.name) || /^simulator|python/.test(error?.message ?? "") ? "script" : "unclear");

/** 🏁️ Turns named checks into a verdict with cause and evidence and records the row. */
function record(row, from, shot) {
  const failed = Object.entries(row.checks ?? {}).filter(([, value]) => value !== "ok").map(([name, value]) => [name, value, causeOf(name, value, row)]);
  const errors = events.slice(from);
  if (errors.length) failed.push(["errors", `${errors.length}, first: ${errors[0].text}`, "editor"]);
  if (row.thrown) failed.push(["stopped", String(row.thrown.message ?? row.thrown).split("\n")[0].slice(0, 400), causeOfError(row.thrown)]);
  row.status ??= row.thrown ? (row.thrown instanceof NotRun ? "not run" : "failed") : failed.length ? "failed" : "passed";
  const causes = failed.map(entry => entry[2]);
  if (failed.length) row.cause = ["editor", "unclear", "script"].find(cause => causes.includes(cause));
  row.reason ??= failed.map(([name, value, cause]) => `${name} [${cause}]: ${value}`).join("; ") + (failed.length && shot ? ` (screenshot ${row.locale}-${shot}.png)` : "");
  delete row.thrown;
  report.rows.push(row);
  console.log(`${row.locale} ${row.phase} ${row.name} ${row.status} ${row.cause ?? ""} ${row.reason}`.slice(0, 300));
  write();
  return row;
}
//#endregion 🔖️Report

//#region 🔖️Browser
const NOISE = /favicon|Download the React DevTools|\[stale\]|staged plugin module|transform freshness/iu;
const surfaceSelector = pane => `[data-surface-id="window:cad-play-${pane}"], [data-surface-id="cad.play.scene3d/${pane}"]`;

/** 📮️ Notes when the page posts to a worker and when the worker answers, for the breakdown of the update latency. */
function instrumentPage() {
  const log = (window.__cadWire = { posts: [], replies: [] });
  const post = Worker.prototype.postMessage;
  const heard = new WeakSet();
  Worker.prototype.postMessage = function (...data) {
    if (!heard.has(this)) {
      heard.add(this);
      this.addEventListener("message", event => log.replies.push(performance.timeOrigin + event.timeStamp));
    }
    log.posts.push(performance.timeOrigin + performance.now());
    return post.apply(this, data);
  };
}

/** ⚙️ Notes inside a worker when a message arrives and when it answers: the time the plugin itself takes. */
function instrumentWorker() {
  const log = (self.__cadTurns = []);
  self.addEventListener("message", event => log.push(["in", performance.timeOrigin + event.timeStamp]));
  const post = self.postMessage.bind(self);
  self.postMessage = (...data) => {
    log.push(["out", performance.timeOrigin + performance.now()]);
    return post(...data);
  };
}

/** 🖥️ Boots one locale page of the playground, records errors and requires all four panes without any. */
async function boot(chromium, locale, readyTimeout) {
  const url = new URL(settings.origin);
  if (!url.searchParams.has("plugin")) url.search = "?plugin=cad&role=editor&example=default";
  const launch = { headless: !settings.headed, args: process.platform === "darwin" ? ["--use-angle=metal"] : [] };
  const channel = settings.channel ?? (existsSync(chromium.executablePath()) ? undefined : "chrome");
  const browser = await chromium.launch({ ...launch, channel });
  report.browser = `${channel ?? "playwright chromium"} ${browser.version()}`;
  try {
    const context = await browser.newContext({ viewport: { width: 1920, height: 1200 }, locale: locale === "de" ? "de-DE" : "en-US" });
    await context.addInitScript(value => localStorage.setItem("ui.chrome.locale", value), locale);
    await context.addInitScript(instrumentPage);
    const page = await context.newPage();
    const from = events.length;
    page.on("worker", worker => worker.evaluate(instrumentWorker).catch(() => {}));
    page.on("pageerror", error => events.push({ type: "pageerror", text: String(error).slice(0, 600) }));
    page.on("console", message => { if (message.type() === "error" && !NOISE.test(message.text())) events.push({ type: "console", text: message.text().slice(0, 600) }); });
    page.on("requestfailed", request => events.push({ type: "requestfailed", text: `${request.method()} ${new URL(request.url()).pathname}: ${request.failure()?.errorText}` }));
    page.on("response", response => { if (response.status() >= 400 && !NOISE.test(response.url())) events.push({ type: "http", text: `${response.status()} ${new URL(response.url()).pathname}` }); });
    await page.goto(url.href, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: readyTimeout });
    if (await page.evaluate(() => Boolean(document.documentElement.dataset.semioOsError))) throw new Error("the shell reports semioOsError");
    for (const pane of ["shape", "building", "energy", "structure-classic"]) await page.locator(surfaceSelector(pane)).first().waitFor({ state: "visible", timeout: readyTimeout });
    const session = { browser, page, locale };
    const view = paneOf(session, "shape");
    await view.open("search");
    const placeholder = await view.field.getAttribute("placeholder");
    const expectedPlaceholder = locale === "de" ? "Taste, Wert oder Befehl" : "Key, value or command";
    if (!placeholder?.startsWith(expectedPlaceholder)) throw new Error(`locale ${locale} not applied: action field placeholder is ${placeholder}`);
    await page.screenshot({ path: join(output, `${locale}-load.png`) });
    record({ phase: "load", name: "editor", locale, checks: {} }, from, "load");
    return session;
  } catch (error) {
    await browser.close();
    throw error;
  }
}

/** 🪟️ One pane of the running editor, driven only through pointer and keyboard. */
function paneOf(session, id) {
  const { page } = session;
  const surface = page.locator(surfaceSelector(id)).first();
  const body = surface.locator('xpath=ancestor::*[@data-slot="window-body"][1]');
  const field = body.locator('[data-slot="window-search-body"] [data-slot="search"] input').first();
  const settle = (ms = 400) => page.waitForTimeout(ms);
  const open = async overlay => {
    const toggle = body.locator(`[data-slot="window-${overlay}-overlay"] [data-slot="window-pane-chrome-toggle"][aria-expanded="false"]`).first();
    if (await toggle.count()) {
      await toggle.click({ timeout: 5000 });
      await settle(200);
    }
  };
  const fold = async () => {
    const toggles = body.locator('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"][aria-expanded="true"], [data-slot="window-search-overlay"] [data-slot="window-pane-chrome-toggle"][aria-expanded="true"]');
    while (await toggles.count()) {
      await toggles.first().click({ timeout: 5000 });
      await settle(100);
    }
  };
  const hud = async () => {
    await open("engagement");
    return body.evaluate(element => {
      const hud = element.querySelector('[data-slot="engagement"]');
      return {
        active: hud?.getAttribute("data-session-active") === "true",
        heading: element.querySelector('[data-slot="engagement-step-heading"]')?.textContent?.trim() ?? null,
        rows: [...element.querySelectorAll('[data-slot="engagement-status-item"]')].map(node => node.textContent.trim()),
        annotations: [...element.querySelectorAll('[data-slot="world-annotation-list"] li')].map(node => node.textContent.trim()),
        refusal: element.querySelector('[data-slot="tool-pick-refusal"]')?.textContent?.trim() ?? "",
      };
    });
  };
  const camera = () => surface.evaluate(element => ({ camera: JSON.parse(element.getAttribute("data-viewport-camera-json")), rect: element.getBoundingClientRect().toJSON() }));
  const projector = async () => {
    const { PerspectiveCamera, OrthographicCamera, Vector3 } = await import("three");
    const { camera: state, rect } = await camera();
    const ortho = String(state.projection ?? "").toLowerCase().includes("ortho") || state.fov === null;
    const view = ortho ? new OrthographicCamera(-rect.width / 2, rect.width / 2, rect.height / 2, -rect.height / 2, 0.01, 100000) : new PerspectiveCamera(state.fov, rect.width / rect.height, 0.01, 100000);
    view.up.fromArray(state.up ?? [0, 0, 1]);
    view.position.fromArray(state.position);
    view.lookAt(new Vector3().fromArray(state.target));
    view.zoom = state.zoom;
    view.updateProjectionMatrix();
    view.updateMatrixWorld();
    return world => {
      const ndc = new Vector3(world[0], world[1], world[2] ?? 0).project(view);
      return [rect.x + ((ndc.x + 1) / 2) * rect.width, rect.y + ((1 - ndc.y) / 2) * rect.height];
    };
  };
  const centre = async () => {
    const { rect } = await camera();
    return [rect.x + rect.width / 2, rect.y + rect.height / 2];
  };
  const groundAt = async (fx, fy) => {
    const project = await projector();
    const { rect } = await camera();
    const goal = [rect.x + rect.width * fx, rect.y + rect.height * fy];
    let point = [0, 0];
    for (let step = 0; step < 12; step++) {
      const at = project(point), dx = project([point[0] + 0.01, point[1]]), dy = project([point[0], point[1] + 0.01]);
      const a = (dx[0] - at[0]) / 0.01, b = (dy[0] - at[0]) / 0.01, c = (dx[1] - at[1]) / 0.01, d = (dy[1] - at[1]) / 0.01;
      const det = a * d - b * c;
      if (!det) break;
      point = [point[0] + (d * (goal[0] - at[0]) - b * (goal[1] - at[1])) / det, point[1] + (a * (goal[1] - at[1]) - c * (goal[0] - at[0])) / det];
    }
    return point;
  };
  const reachable = ([x, y]) => page.evaluate(({ x, y, selector }) => document.elementFromPoint(x, y)?.closest("[data-surface-id]")?.matches(selector) ?? false, { x, y, selector: surfaceSelector(id) });
  const fit = async points => {
    const middle = [0, 1].map(axis => (Math.min(...points.map(point => point[axis])) + Math.max(...points.map(point => point[axis]))) / 2);
    await fold();
    for (let notch = 0; notch < 16; notch++) {
      const ground = await groundAt(0.55, 0.6);
      const anchor = [Math.round(ground[0] - middle[0]), Math.round(ground[1] - middle[1])];
      const project = await projector();
      let visible = true;
      for (const [x, y, z = 0] of points) visible &&= await reachable(project([x + anchor[0], y + anchor[1], z]));
      if (visible) return anchor;
      await page.mouse.move(...(await centre()));
      await page.mouse.wheel(0, 240);
      await settle(600);
    }
    throw new NotRun(`the points of the run do not fit into pane ${id}`);
  };
  const orbit = async (acceptable, what) => {
    for (let turn = 0; turn < 14; turn++) {
      if (acceptable((await camera()).camera)) return turn;
      const [x, y] = await centre();
      await page.keyboard.down("Alt");
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + 90, y + (turn % 4 === 3 ? -60 : 0), { steps: 6 });
      await page.mouse.up();
      await page.keyboard.up("Alt");
      await settle(500);
    }
    throw new NotRun(`orbiting did not bring ${what} into view`);
  };
  const point = async (world, verb) => {
    const screen = (await projector())(world);
    if (!(await reachable(screen))) await fold();
    if (!(await reachable(screen))) {
      const hit = await page.evaluate(({ x, y }) => {
        const element = document.elementFromPoint(x, y);
        const owner = element?.closest("[data-surface-id]");
        return { screen: [x, y], hit: element ? `${element.tagName.toLowerCase()}${element.id ? `#${element.id}` : ""}` : null, slot: element?.closest("[data-slot]")?.getAttribute("data-slot") ?? null, surface: owner?.getAttribute("data-surface-id") ?? null };
      }, { x: screen[0], y: screen[1] });
      throw new NotRun(`world point ${world.map(value => value.toFixed(2)).join(",")} of pane ${id} is off screen or covered: ${JSON.stringify(hit)}`);
    }
    await page.mouse.move(...screen, { steps: 3 });
    if (verb !== "move") {
      await settle(150);
      await page.mouse.down({ button: verb });
      await page.mouse.up({ button: verb });
    }
    await settle();
  };
  const focusViewport = async () => {
    const screen = await centre();
    if (!(await reachable(screen))) await fold();
    await page.mouse.move(...screen);
    await page.mouse.down({ button: "middle" });
    await page.mouse.up({ button: "middle" });
    await settle(150);
  };
  const press = async name => {
    await focusViewport();
    await page.keyboard.press(name);
    await settle(500);
  };
  const submit = async line => {
    await open("search");
    await field.click({ timeout: 8000 });
    await page.keyboard.press("ControlOrMeta+a");
    await page.keyboard.type(line, { delay: 25 });
    await settle(400);
    await page.keyboard.press("Enter");
    await settle(600);
  };
  const value = async number => {
    await focusViewport();
    await page.keyboard.type(String(number).replace(".", session.locale === "de" ? "," : "."), { delay: 40 });
    await settle(300);
    await page.keyboard.press("Enter");
    await settle(600);
  };
  const escape = async () => {
    let presses = 0;
    while ((await hud()).active && presses < 4) {
      await press("Escape");
      presses++;
    }
    return presses;
  };
  const shot = name => body.screenshot({ path: join(output, `${session.locale}-${name}.png`) }).catch(() => {});
  return { id, surface, body, field, settle, open, fold, hud, camera, projector, centre, groundAt, reachable, fit, orbit, point, focusViewport, press, submit, value, escape, shot, page };
}

/** ⏭️ A check that could not be exercised, as opposed to one that failed. */
class NotRun extends Error {}

/** 🔏️ Per pane the instances with a content fingerprint and world bounding box: the observable document. */
const observe = page => page.evaluate(() => Object.fromEntries([...document.querySelectorAll("[data-surface-id][data-instances-json]")].map(element => {
  const read = name => JSON.parse(element.getAttribute(name) || "[]");
  const meshes = new Map(read("data-meshes-json").map(mesh => [mesh.id, mesh.data ?? {}]));
  return [element.getAttribute("data-surface-id"), Object.fromEntries(read("data-instances-json").map(instance => {
    const data = meshes.get(instance.meshId ?? instance.id) ?? {};
    const scale = Array.isArray(instance.scale) ? instance.scale : Array(3).fill(instance.scale ?? 1);
    const [qx, qy, qz, qw] = instance.rotation?.length === 4 ? instance.rotation : [0, 0, 0, 1];
    const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
    let hash = 0;
    for (const values of [data.positions ?? [], data.edgePositions ?? data.edge_positions ?? []]) {
      for (let at = 0; at + 2 < values.length; at += 3) {
        const v = [values[at] * scale[0], values[at + 1] * scale[1], values[at + 2] * scale[2]];
        const t = [2 * (qy * v[2] - qz * v[1]), 2 * (qz * v[0] - qx * v[2]), 2 * (qx * v[1] - qy * v[0])];
        const world = [v[0] + qw * t[0] + qy * t[2] - qz * t[1], v[1] + qw * t[1] + qz * t[0] - qx * t[2], v[2] + qw * t[2] + qx * t[1] - qy * t[0]].map((value, axis) => value + (instance.position?.[axis] ?? 0));
        for (let axis = 0; axis < 3; axis++) {
          min[axis] = Math.min(min[axis], world[axis]);
          max[axis] = Math.max(max[axis], world[axis]);
          hash = (hash + Math.round(world[axis] * 1000) * ((at % 97) + axis + 1)) % 1000000007;
        }
      }
    }
    return [instance.id, { hash, min, max }];
  }))];
})));
const flatten = state => Object.entries(state).flatMap(([surface, rows]) => Object.entries(rows).map(([id, row]) => [`${surface}#${id}`, row]));
const print = state => JSON.stringify(flatten(state).map(([id, row]) => [id, row.hash]).sort());
const size = state => flatten(state).length;
const changed = (before, after) => {
  const old = new Map(flatten(before).map(([id, row]) => [id, row.hash]));
  return flatten(after).filter(([id, row]) => old.get(id) !== row.hash);
};

/** 🛟️ Waits for the document to satisfy a predicate and returns the last observation. */
async function until(page, predicate, timeout = 15000) {
  const end = Date.now() + timeout;
  let state = await observe(page);
  while (!predicate(state) && Date.now() < end) {
    await page.waitForTimeout(250);
    state = await observe(page);
  }
  return { ok: predicate(state), state };
}

async function undo(view) {
  await view.focusViewport();
  await view.page.keyboard.press("ControlOrMeta+z");
  await view.settle(700);
}

const promptShown = (hud, look, locale) => hud.heading !== null && look.prompt[locale].some(text => hud.heading === `${locale === "de" ? "Schritt" : "Step"}: ${text}`);
const CAPS = { f: "f ⏎", x: "x Esc", u: "u ⌫", tab: "Tab" };
const missingKeys = (hud, look, locale) => look.keys.filter(row => !row[locale].some(label => hud.rows.some(text => text.includes(`${CAPS[row.key.toLowerCase()] ?? row.key} ${label}`)))).map(row => `${row.key} ${row[locale][0]}`);
const liveOf = hud => JSON.stringify([hud.rows.filter(row => !/^(Step|Schritt):|selected$|ausgewählt$| · /.test(row)), hud.annotations]);

/** 🛑️ The page cannot be driven or read as assumed, so no later verdict would mean anything. */
class ControlError extends Error {
  constructor(message, cause) {
    super(message);
    this.blame = cause;
  }
}

/** 🎛️ Proves focus, camera data and projection before anything is judged: the snap marker the editor draws for a pointer next to a known grid point must appear where this harness projects that point. */
async function verifyControl(session, tools) {
  const view = paneOf(session, "building");
  const evidence = [];
  const fail = async (message, cause) => {
    await session.page.screenshot({ path: join(output, `${session.locale}-control.png`) }).catch(() => {});
    throw new ControlError(`page control is wrong: ${message}. ${evidence.join("; ")} (screenshot ${session.locale}-control.png)`, cause);
  };
  await view.escape();
  await view.focusViewport();
  const focus = await view.surface.evaluate(element => ({ window: element.closest('[data-slot="window"]')?.getAttribute("data-active"), element: element.contains(document.activeElement), active: document.activeElement?.tagName }));
  evidence.push(`focus: window active=${focus.window}, viewport focused=${focus.element}, active element ${focus.active}`);
  if (focus.window !== "true" || ["INPUT", "TEXTAREA"].includes(focus.active)) await fail("a middle click in the building viewport does not focus it", "script");
  const { camera, rect } = await view.camera();
  evidence.push(`camera ${JSON.stringify(camera)}, viewport ${Math.round(rect.width)}x${Math.round(rect.height)}`);
  if (![camera?.position, camera?.target].every(vector => vector?.length === 3 && vector.every(Number.isFinite)) || !(camera.zoom > 0) || rect.width < 100) await fail("the camera data is unusable", "script");
  const before = await observe(session.page);
  const hud = await startByKey(view, findTool(tools, "placeWall"));
  evidence.push(`after key w: active=${hud.active}, heading "${hud.heading}"`);
  if (!hud.active || !hud.heading) await fail("the wall tool cannot be started by its key or its prompt cannot be read", "unclear");
  await view.fold();
  const ground = (await view.groundAt(0.5, 0.65)).map(Math.round);
  let matches = 0;
  for (const offset of [[0, 0], [2, 0], [0, 2]]) {
    const world = [ground[0] + offset[0], ground[1] + offset[1], 0];
    await view.point([world[0] + 0.2, world[1] + 0.15, 0], "move");
    await view.settle(600);
    const expected = (await view.projector())(world);
    const marker = await view.body.evaluate(body => {
      const box = body.querySelector('[data-slot="world-annotation-geometry"] g[data-annotation-id$="-snap"]')?.getBoundingClientRect();
      return box ? [box.x + box.width / 2, box.y + box.height / 2] : null;
    });
    const off = marker ? Math.hypot(marker[0] - expected[0], marker[1] - expected[1]) : null;
    evidence.push(`point ${world.join(",")} expected at ${expected.map(Math.round).join(",")}, snap marker ${marker ? marker.map(Math.round).join(",") : "absent"}`);
    if (off !== null && off <= 4) matches++;
  }
  if (matches < 2) await fail("the snapped position shown does not match the projected screen position of the known point", "unclear");
  await view.escape();
  if (print(before) !== print(await observe(session.page))) await fail("the control check changed the document", "unclear");
  record({ phase: "control", name: "focus, camera and projection", locale: session.locale, checks: {}, findings: [] }, events.length);
}

/** ▶️ Starts a tool the way a user does: its key in the action line, then Enter. */
async function startByKey(view, tool) {
  await view.submit(tool.key);
  return view.hud();
}
//#endregion 🔖️Browser

//#region 🔖️Replay
const onAxis = (point, axis) => {
  const [origin, unit] = axis;
  const share = [0, 1, 2].reduce((sum, at) => sum + (point[at] - origin[at]) * unit[at], 0);
  return origin.map((value, at) => value + share * unit[at]);
};

/** 🔁️ Plays the steps of a simulated job with real pointer and keyboard input and checks prompts and live values on the way. */
async function replay(view, tool, run, simulation, anchor, row) {
  const place = ([x, y, z = 0]) => [x + anchor[0], y + anchor[1], z];
  let held = [], state = simulation.start.state, expectedLive = false, seenLive = false, lastLive = null;
  const wrong = [];
  const picks = Object.fromEntries([...(run.build ?? []).map(builder => [builder.object.id, builder.at]), ...Object.entries(run.picks ?? {})]);
  const pickTarget = async target => {
    const id = typeof target === "string" ? target : target.id;
    const spot = picks[id] ?? target.point;
    if (!spot) throw new NotRun(`no pick point for ${id}`);
    if (target.kind === "face" && target.normal) {
      const world = place(spot);
      await view.orbit(camera => camera.position.reduce((sum, value, axis) => sum + (value - world[axis]) * target.normal[axis], 0) > 0.3 * Math.hypot(...camera.position.map((value, axis) => value - world[axis])), `face ${id}`);
    }
    await view.point(place(spot), "left");
    const { refusal } = await view.hud();
    if (refusal) wrong.push(`pick of ${id} refused: ${refusal}`);
  };
  for (const step of simulation.steps) {
    const payload = Array.isArray(step.payload) ? step.payload : step.payload?.point ?? step.payload?.value ?? step.payload;
    if (step.event === "start") {
      await view.escape();
      await startByKey(view, tool);
    } else if (step.event === "pointer.move" || step.event === "pointer.down") {
      let world = place(payload);
      if (step.axis) {
        await view.orbit(camera => {
          const ray = camera.position.map((value, axis) => value - camera.target[axis]);
          return Math.abs(ray.reduce((sum, value, axis) => sum + value * step.axis[1][axis], 0)) / Math.hypot(...ray) < 0.95;
        }, "the drag axis");
        world = onAxis(world, [place(step.axis[0]), step.axis[1]]);
      }
      await view.point(world, step.event === "pointer.move" ? "move" : "left");
    } else if (step.event === "selection.changed") {
      const targets = step.payload.targets;
      for (const target of targets) if (!held.includes(target.id ?? target)) await pickTarget(target);
      held = targets.map(target => target.id ?? target);
    } else if (step.event === "contextmenu") await view.point(place([0, 0]), "right");
    else if (step.event.startsWith("set.") || step.bare) {
      if (step.bare) await view.value(payload);
      else if (step.arm) {
        await view.press(step.arm);
        await view.value(payload);
      } else {
        row.findings.push(`${step.event} has no key and a bare number goes elsewhere in state ${state}; a user must type the event name`);
        await view.submit(`${step.event} ${payload}`);
      }
    } else if (step.key) await view.press(step.key === "f" && step.event === "confirm" ? "Enter" : step.key);
    else {
      row.findings.push(`no key for ${step.event} in state ${state}; typed the event name`);
      await view.submit(step.event);
    }
    const hud = await view.hud();
    if (step.after.state !== state) {
      held = [];
      if (hud.active && !step.commit && !promptShown(hud, step.after, row.locale)) wrong.push(`state ${step.after.state} expects "${step.after.prompt[row.locale][0]}", shows "${hud.heading}"`);
      state = step.after.state;
    }
    if (step.event === "pointer.move") {
      const live = liveOf(hud);
      if (step.after.live && lastLive !== null && lastLive.simulated !== step.after.liveValue) {
        expectedLive = true;
        seenLive ||= live !== lastLive.shown;
      }
      lastLive = { shown: live, simulated: step.after.liveValue };
    }
  }
  row.checks.steps = wrong.length ? wrong.join(" / ") : "ok";
  if (row.traits) row.traits.seenLive ||= seenLive || Boolean(lastLive && lastLive.shown !== "[[],[]]");
  if (expectedLive) row.checks.liveValues = seenLive ? "ok" : "readouts and dimensions never changed while the pointer moved";
}

/** 🧽️ Undoes until the document is what it was before the run. */
async function restore(view, initial) {
  for (let step = 0; step < 12; step++) {
    if (print(await observe(view.page)) === print(initial)) return;
    await undo(view);
  }
  throw new Error("twelve undo steps did not restore the document");
}

/** 🧱️ Creates one scene object through its own tool and returns the ids of what appeared. */
async function build(view, tools, builder, anchor, row) {
  const tool = findTool(tools, builder.tool);
  const [simulation] = simulate([jobOf(tools, builder)]);
  await view.escape();
  const before = await observe(view.page);
  await startByKey(view, tool);
  await replay(view, tool, builder, simulation, anchor, row);
  const built = await until(view.page, state => size(state) > size(before));
  await view.escape();
  if (!built.ok) throw new NotRun(`scene object ${builder.object.id} could not be created with ${builder.tool}`);
}

/** 🏗️ Executes one committed run: scene, replay, comparison with the simulator and undo in as many steps as commits. */
async function committedRun(session, tools, run) {
  const tool = findTool(tools, run.tool);
  const row = { phase: "run", name: run.name, id: tool.id, locale: session.locale, checks: {}, findings: [] };
  const from = events.length;
  const view = paneOf(session, tool.pane);
  let initial = null;
  row.traits = { picks: false, orbits: false, handDerived: Boolean(run.bbox), read: false, seenLive: false };
  try {
    const [simulation] = simulate([jobOf(tools, run)]);
    const expected = expectation(run, simulation);
    row.traits.picks = simulation.steps.some(step => step.event === "selection.changed");
    row.traits.orbits = simulation.steps.some(step => step.axis);
    const points = [...simulation.steps.filter(step => step.event.startsWith("pointer.")).map(step => (Array.isArray(step.payload) ? step.payload : step.payload.point)), ...(run.build ?? []).flatMap(builder => [builder.at, ...(builder.object.points ?? corners(builder.object))]).filter(Boolean)];
    await view.escape();
    const anchor = await view.fit(points.length ? points : [[0, 0, 0]]);
    initial = await observe(view.page);
    for (const builder of run.build ?? []) await build(view, tools, builder, anchor, { ...row, checks: {} });
    const before = await observe(view.page);
    const started = await startByKey(view, tool);
    row.traits.read = Boolean(started.heading ?? started.rows.length);
    row.checks.startByKey = started.active && promptShown(started, simulation.start, session.locale) ? "ok" : `key "${tool.key}" shows ${started.heading ?? started.rows.join(" | ")}`;
    if (!started.active) throw new NotRun(`key "${tool.key}" did not start the tool`);
    await replay(view, tool, run, simulation, anchor, row);
    if (run.measure !== undefined) {
      await view.settle(1500);
      const hud = await view.hud();
      const wanted = new RegExp(`\\b${run.measure}([.,]0+)?(?![.,]?\\d)`);
      const shown = [hud.heading, ...hud.rows, ...hud.annotations].filter(Boolean);
      row.checks.result = shown.some(text => !/selected|ausgewählt/.test(text) && wanted.test(text)) ? "ok" : `expected ${run.measure}, shown ${shown.join(" | ")}`;
      await view.shot(`run-${run.name}`);
      row.checks.documentUnchanged = print(await observe(view.page)) === print(before) ? "ok" : "a measurement changed the document";
      await view.escape();
    } else {
      const done = await until(view.page, state => print(state) !== print(before));
      await view.settle(1000);
      const after = await observe(view.page);
      await view.shot(`run-${run.name}`);
      await view.escape();
      if (!done.ok) row.checks.result = `nothing was committed; shown ${(await view.hud()).rows.join(" | ")}`;
      else {
        const fresh = changed(before, after);
        const got = fresh.length ? vectors(fresh.flatMap(([, item]) => [item.min, item.max])) : null;
        const want = offsetBox(expected.box, [anchor[0], anchor[1], 0]);
        const off = got ? Math.max(...[0, 1, 2].flatMap(axis => [Math.abs(got.min[axis] - want.min[axis]), Math.abs(got.max[axis] - want.max[axis])])) : Infinity;
        row.checks.result = off <= expected.tolerance ? "ok" : `bounding box ${JSON.stringify(got)} differs from the simulator's ${JSON.stringify(want)}`;
        const appeared = fresh.filter(([id]) => !flatten(before).some(([known]) => known === id)).length;
        if (expected.parts) row.checks.objectCount = appeared === expected.parts ? "ok" : `${appeared} new objects, the simulator commits ${expected.parts} parts`;
        for (let step = 0; step < expected.commits; step++) await undo(view);
        const reverted = await until(view.page, state => print(state) === print(before));
        row.checks.undoInOneStep = reverted.ok ? "ok" : `after ${expected.commits} undo: ${size(reverted.state)} objects, expected ${size(before)}`;
      }
    }
  } catch (error) {
    row.thrown = error;
    await view.shot(`run-${run.name}`);
  }
  await view.escape().catch(() => {});
  if (initial) await restore(view, initial).catch(error => report.problems.push(`${run.name}: the scene of the run could not be removed: ${String(error.message ?? error).slice(0, 200)}`));
  return record(row, from, `run-${run.name}`);
}
//#endregion 🔖️Replay

//#region 🔖️ToolPass
/** 🔑️ Every tool: starts by its key, shows prompt, keys and live values, leaves with Escape and changes nothing. */
async function toolPass(session, tools) {
  const list = tools.filter(selected);
  const infos = simulate(list.map(tool => ({ spec: tool.path, events: [move(0, 0), move(3, 2)] })));
  for (const [index, tool] of list.entries()) {
    const info = infos[index];
    const row = { phase: "tool", name: tool.id, locale: session.locale, checks: {}, findings: [] };
    const from = events.length;
    try {
      if (!tool.pane) throw new Error(`no pane presents ${tool.model}`);
      const view = paneOf(session, tool.pane);
      await view.escape();
      const before = await observe(view.page);
      let hud = await startByKey(view, tool);
      row.traits = { read: Boolean(hud.heading ?? hud.rows.length), seenLive: false };
      row.checks.startByKey = hud.active ? "ok" : `key "${tool.key}" started nothing: ${hud.rows.join(" | ")}`;
      if (hud.active) {
        row.checks.prompt = promptShown(hud, info.start, session.locale) ? "ok" : `expected "${info.start.prompt[session.locale][0]}", shown "${hud.heading}"`;
        const missing = missingKeys(hud, info.start, session.locale);
        row.checks.keys = missing.length ? `missing in the key row: ${missing.join(", ")}` : "ok";
        const [first, second] = info.steps.map(step => step.after);
        if (second.live) {
          const anchor = await view.fit([[0, 0, 0], [3, 2, 0]]);
          await view.point([anchor[0], anchor[1], 0], "move");
          const one = liveOf(await view.hud());
          await view.point([anchor[0] + 3, anchor[1] + 2, 0], "move");
          hud = await view.hud();
          const two = liveOf(hud);
          const present = hud.rows.some(text => text.includes(": ") && !/^(Step|Schritt):/.test(text)) || hud.annotations.length > 0;
          if (!present) row.checks.liveValues = "no readout or dimension while the pointer moves";
          row.traits.seenLive = present;
          if (present) row.checks.liveValues = first.liveValue === second.liveValue || one !== two ? "ok" : "live values do not follow the pointer";
        } else row.findings.push("the asset declares no live value in the first state");
        await view.shot(`tool-${tool.id}`);
        const presses = await view.escape();
        row.checks.escape = (await view.hud()).active ? `still active after ${presses} Escape` : "ok";
        if (presses > 1) row.findings.push(`needed ${presses} Escape presses`);
      }
      row.checks.documentUnchanged = print(before) === print(await observe(view.page)) ? "ok" : "the document changed";
    } catch (error) {
      row.thrown = error;
    }
    if (row.thrown || Object.values(row.checks).some(value => value !== "ok")) await session.page.screenshot({ path: join(output, `${session.locale}-failed-${tool.id}.png`) }).catch(() => {});
    record(row, from, `failed-${tool.id}`);
  }
}
//#endregion 🔖️ToolPass

//#region 🔖️Speed
/** ⏱️ Pointer move to changed preview, readout or dimension, one move at a time, with the frame times during the same moves. */
async function measure(view, path) {
  const { page } = view;
  await view.hud();
  const project = await view.projector();
  for (const share of [0, 0.5, 1]) if (!(await view.reachable(project(path(share))))) throw new NotRun("the pointer path is off screen or covered");
  await view.body.evaluate(body => {
    const probe = (window.__cadProbe = { sent: null, latencies: [], samples: [], frames: [], last: 0, running: true });
    window.__cadWire.posts.length = 0;
    window.__cadWire.replies.length = 0;
    probe.input = event => { probe.sent = event.timeStamp; };
    window.addEventListener("pointermove", probe.input, true);
    probe.observer = new MutationObserver(records => {
      const relevant = records.some(record => {
        const node = record.target.nodeType === 1 ? record.target : record.target.parentElement;
        return record.type === "attributes" || node?.closest('[data-slot="engagement"], [data-slot="world-annotation-list"]');
      });
      if (!relevant || probe.sent === null) return;
      const sent = probe.sent;
      probe.sent = null;
      requestAnimationFrame(() => setTimeout(() => {
        const done = performance.now();
        probe.latencies.push(done - sent);
        probe.samples.push([performance.timeOrigin + sent, performance.timeOrigin + done]);
      }, 0));
    });
    probe.observer.observe(body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["data-engagement-preview-json", "data-annotation-count"] });
    const frame = now => {
      if (!probe.running) return;
      if (probe.last) probe.frames.push(now - probe.last);
      probe.last = now;
      requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  });
  const moves = settings.moves;
  let silent = 0;
  for (let index = 0; index < moves && silent < 5; index++) {
    const before = await page.evaluate(() => window.__cadProbe.latencies.length);
    await page.mouse.move(...project(path(index / moves)));
    const answered = await page.waitForFunction(count => window.__cadProbe.latencies.length > count, before, { timeout: 2000, polling: "raf" }).then(() => true, () => false);
    silent = answered ? 0 : silent + 1;
  }
  const turns = (await Promise.all(page.workers().map(worker => worker.evaluate(() => self.__cadTurns?.splice(0) ?? []).catch(() => [])))).flatMap(log => {
    const spans = [];
    let since = null;
    for (const [kind, at] of log) {
      if (kind === "in") since ??= at;
      else if (since !== null) {
        spans.push([since, at]);
        since = null;
      }
    }
    return spans;
  });
  return page.evaluate(({ moves, turns }) => {
    const probe = window.__cadProbe;
    probe.running = false;
    probe.observer.disconnect();
    window.removeEventListener("pointermove", probe.input, true);
    const stats = values => {
      const sorted = [...values].sort((a, b) => a - b);
      const at = share => (sorted.length ? Math.round(sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * share) - 1)] * 10) / 10 : null);
      return { p50: at(0.5), p95: at(0.95), max: at(1) };
    };
    const split = probe.samples.flatMap(([input, done]) => {
      const post = window.__cadWire.posts.find(at => at >= input && at <= done);
      const reply = window.__cadWire.replies.findLast(at => at >= (post ?? Infinity) && at <= done);
      if (post === undefined || reply === undefined) return [];
      const inside = turns.filter(([from, to]) => from >= post && to <= reply);
      const plugin = inside.length ? inside.reduce((sum, [from, to]) => sum + to - from, 0) : null;
      return [{ host: post - input, plugin, transfer: plugin === null ? null : reply - post - plugin, render: done - reply }];
    });
    const part = name => (split.some(row => row[name] !== null) ? stats(split.map(row => row[name]).filter(value => value !== null)) : null);
    return { moves, answered: probe.latencies.length, latency: stats(probe.latencies), frame: stats(probe.frames), parts: { host: part("host"), plugin: part("plugin"), transfer: part("transfer"), render: part("render"), samples: split.length } };
  }, { moves, turns });
}

/** ⚖️ Grades one measurement: the display must update, then both p95 values decide. */
function judgeSpeed(row) {
  if (row.answered < row.moves * 0.9) return { status: "failed", cause: row.answered ? "editor" : "unclear", reason: `display missing for ${row.moves - row.answered} of ${row.moves} moves` };
  const over = [["update", row.latency.p95, settings.latencyBudget], ["frame", row.frame.p95, settings.frameBudget]].filter(([, value, budget]) => value > budget);
  if (!over.length) return { status: "passed", reason: "" };
  return { status: over.some(([, value]) => value > settings.failAbove) ? "failed" : "too slow", cause: "editor", reason: over.map(([name, value, budget]) => `${name} p95 ${value} ms over ${budget} ms`).join(", ") };
}

/** 🪟️ A wall of 60 m with forty windows, placed through the UI. */
const longWall = { object: { id: "long-wall", typology: "building.building.wall", origin: [0, -0.1, 0], extent: [60, 0.2, 2.7] }, tool: "placeWall", events: [down(0, 0), move(60, 0), down(60, 0), key("f")] };
const opening = index => {
  const x = 1 + index * 1.4;
  return { object: { id: `window-${index}`, typology: "building.building.window" }, build: [longWall], tool: "placeWindow", events: [move(x, 0), ["set.width", 1], down(x, 0), enter] };
};

/** 🚀️ Frame time and update latency of wall, railing, window next to forty openings and move, empty and with 1,000 more objects. */
async function speedPass(session, tools) {
  const buildingView = paneOf(session, "building");
  const shapeView = paneOf(session, "shape");
  const scratch = { locale: session.locale, checks: {}, findings: [] };
  const scenarios = [
    { name: "wall", tool: "placeWall", view: buildingView, ready: async (view, at) => view.point(at(0, 6), "left"), path: at => share => at(1 + share * 8, 6 + share * 3) },
    { name: "railing", tool: "placeRailing", view: buildingView, ready: async (view, at) => view.point(at(0, 10), "left"), path: at => share => at(1 + share * 8, 10 + share * 3) },
    { name: "window-40-openings", tool: "placeWindow", view: buildingView, ready: async () => {}, path: at => share => at(56.5 + share * 3, 0) },
    { name: "move", tool: "transform.move", view: shapeView, ready: async (view, at) => { await view.point(at(0.5, 0.5, 2), "left"); await view.press("Enter"); await view.point(at(0, 0), "left"); }, path: at => share => at(1 + share * 6, share * 4) },
  ];
  let wallAnchor, boxAnchor, openings = 0;
  try {
    wallAnchor = await buildingView.fit([[0, 0, 0], [60, 0, 0], [0, 14, 0]]);
    await build(buildingView, tools, longWall, wallAnchor, scratch);
    for (let index = 0; index < 40; index++) {
      await build(buildingView, tools, opening(index), wallAnchor, scratch);
      openings++;
    }
  } catch (error) {
    report.problems.push(`speed scene: ${openings} of 40 openings: ${String(error.message ?? error).slice(0, 300)}`);
  }
  try {
    boxAnchor = await shapeView.fit([[0, 0, 0], [8, 6, 0]]);
    await build(shapeView, tools, box("speed-box", 0, 0), boxAnchor, scratch);
  } catch (error) {
    report.problems.push(`speed box: ${String(error.message ?? error).slice(0, 300)}`);
  }
  const measureAll = async scene => {
    for (const scenario of scenarios) {
      const row = { name: scenario.name, scene };
      try {
        const anchor = scenario.view === shapeView ? boxAnchor : wallAnchor;
        if (!anchor) throw new NotRun("its scene could not be built");
        if (scenario.name.startsWith("window") && openings < 40) throw new NotRun(`only ${openings} of 40 openings exist`);
        const at = (x, y, z = 0) => [x + anchor[0], y + anchor[1], z];
        const tool = findTool(tools, scenario.tool);
        await scenario.view.escape();
        row.objects = size(await observe(session.page));
        if (!(await startByKey(scenario.view, tool)).active) throw new Error(`key "${tool.key}" did not start the tool`);
        await scenario.ready(scenario.view, at);
        Object.assign(row, await measure(scenario.view, scenario.path(at)));
        await scenario.view.shot(`speed-${scenario.name}-${scene}`);
        Object.assign(row, judgeSpeed(row), { reason: [judgeSpeed(row).reason, `screenshot ${session.locale}-speed-${scenario.name}-${scene}.png`].filter(Boolean).join("; ") });
      } catch (error) {
        Object.assign(row, { status: error instanceof NotRun ? "not run" : "failed", cause: causeOfError(error), reason: String(error.message ?? error).split("\n")[0].slice(0, 400) });
      }
      await scenario.view.escape().catch(() => {});
      report.speed.push(row);
      console.log(`speed ${row.name} ${scene} ${row.status} ${row.reason ?? ""}`);
      write();
    }
  };
  await measureAll("example");
  const start = size(await observe(session.page));
  try {
    const columns = findTool(tools, "placeColumn");
    const anchor = await buildingView.fit([[0, 20, 0], [33, 53, 0]]);
    for (const [x, y] of [[0, 20], [17, 20], [0, 37], [17, 37]]) {
      await buildingView.escape();
      const before = size(await observe(session.page));
      await startByKey(buildingView, columns);
      await buildingView.press("Tab");
      await buildingView.point([anchor[0] + x, anchor[1] + y, 0], "left");
      await buildingView.value(1);
      await buildingView.point([anchor[0] + x + 15, anchor[1] + y + 15, 0], "left");
      if (!(await until(session.page, state => size(state) >= before + 200, 90000)).ok) throw new Error("a column grid did not appear");
    }
    await buildingView.escape();
  } catch (error) {
    report.problems.push(`1,000 objects: ${String(error.message ?? error).slice(0, 300)}`);
  }
  const added = size(await observe(session.page)) - start;
  if (added >= 1000) await measureAll("1000-objects");
  else for (const scenario of scenarios) report.speed.push({ name: scenario.name, scene: "1000-objects", objects: added, status: "not run", cause: "unclear", reason: `only ${added} of 1,000 objects could be added` });
}
//#endregion 🔖️Speed

const tools = readTools();
if (settings.dryRun) dryRun(tools);
else {
  if (!settings.origin) {
    console.error("pass --origin <origin> (or set SEMIO_PROBE_URL) of the running playground");
    process.exit(2);
  }
  mkdirSync(output, { recursive: true });
  report.origin = new URL(settings.origin).origin;
  const { chromium } = await import("playwright");
  const planned = (phase, locale) => (phase === "tools" ? tools.filter(selected).map(tool => ({ phase: "tool", name: tool.id, locale })) : phase === "runs" ? (settings.smoke ? smokeRuns : runs).filter(run => selected(findTool(tools, run.tool))).map(run => ({ phase: "run", name: run.name, locale })) : []);
  const watchdog = settings.smoke && setTimeout(() => {
    report.problems.push("smoke exceeded two minutes");
    write();
    console.error(report.problems.at(-1));
    process.exit(1);
  }, 118000);
  const phases = settings.smoke ? ["runs"] : settings.phases;
  let stop = false;
  for (const locale of settings.locales) {
    if (stop) {
      report.rows.push(...phases.flatMap(phase => planned(phase, locale)).map(row => ({ ...row, status: "not run", cause: "script", reason: "stopped: page control is wrong" })));
      write();
      continue;
    }
    let session;
    try {
      session = await boot(chromium, locale, settings.smoke ? 80000 : 300000);
      await verifyControl(session, tools);
      if (phases.includes("tools")) await toolPass(session, tools);
      if (phases.includes("runs")) for (const run of (settings.smoke ? smokeRuns : runs).filter(run => selected(findTool(tools, run.tool)))) await committedRun(session, tools, run);
      if (phases.includes("speed") && locale === settings.locales[0]) await speedPass(session, tools);
    } catch (error) {
      report.problems.push(`${locale}: ${String(error.message ?? error).slice(0, 1500)}`);
      console.error(report.problems.at(-1));
      if (error instanceof ControlError) {
        stop = true;
        record({ phase: "control", name: "focus, camera and projection", locale, status: "failed", cause: error.blame, reason: `[${error.blame}] ${error.message}` }, events.length);
      } else if (!session) record({ phase: "load", name: "editor", locale, status: "failed", cause: events.length ? "editor" : causeOfError(error), reason: report.problems.at(-1) }, events.length);
    } finally {
      await session?.browser.close();
    }
    const done = new Set(report.rows.filter(row => row.locale === locale).map(row => `${row.phase} ${row.name}`));
    report.rows.push(...phases.flatMap(phase => planned(phase, locale)).filter(row => !done.has(`${row.phase} ${row.name}`)).map(row => ({ ...row, status: "not run", cause: stop ? "script" : "unclear", reason: stop ? "stopped: page control is wrong" : (report.problems.at(-1) ?? "the phase ended early") })));
    write();
  }
  if (watchdog) clearTimeout(watchdog);
  const rows = [...report.rows, ...report.speed];
  const count = status => rows.filter(row => row.status === status).length;
  console.log(`passed ${count("passed")}, too slow ${count("too slow")}, failed ${count("failed")}, not run ${count("not run")}; ${join(output, "result.md")}`);
  process.exitCode = count("failed") || count("too slow") || count("not run") || report.problems.length ? 1 : 0;
}
