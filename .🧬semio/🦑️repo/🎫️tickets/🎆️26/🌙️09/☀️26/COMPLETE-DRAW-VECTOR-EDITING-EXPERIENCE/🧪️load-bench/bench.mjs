/** 🔬️ Loads one stored drawing into the built draw component through the host's own runtime and prints every crossing.
 * node --experimental-wasm-jspi bench.mjs <archive-file> ; PRODUCTS, TRACE=all|load|off, LIMIT_S */
import { Worker as Thread } from "node:worker_threads";
import { mkdir, readdir, readFile, symlink, writeFile } from "node:fs/promises";
import { pathToFileURL, fileURLToPath } from "node:url";
const ORIGINAL = process.env.PRODUCTS ?? "/Users/ueli/semio-draw-backup-2026-12-23/products-27dbb94da19c/browser/prototype";
/** 🪙️ `LOAN=N` lends one poll at most N fuel of what is left of the operation's stock, in the one place that writes a
 * poll's loan (`originalContextBudgetWit`, built into the bridge); `SET="name=value;…"` changes numbers of the bridge. Both run a
 * copy of the bridge; everything else stays the originals (linked, never written). */
const LOANED = "fuel: BigInt(turn.budgetFuel), deadlineUs: turn.deadlineUs";
async function variant(set, loan) {
  const cap = process.env.CAP, built = cap && (await readFile(`${ORIGINAL}/modules/🖍️draw/🌉️bridge.js`, "utf8")).includes("const ORIGINAL_TURN_LOAN_FUEL=");
  if (built) set = [set, `ORIGINAL_TURN_LOAN_FUEL=${cap === "on" ? 1_000_000 : Number.MAX_SAFE_INTEGER}`].filter(Boolean).join(";");
  else if (cap === "on") loan = "1000000";
  if (!set && !loan && !process.env.PROBE && !process.env.LEND_US) return ORIGINAL;
  const root = decodeURIComponent(new URL(`./🗑️generated/variant-${process.pid}/`, import.meta.url).pathname), from = `${ORIGINAL}/modules/🖍️draw`, to = `${root}modules/🖍️draw`;
  await mkdir(to, { recursive: true });
  for (const name of await readdir(`${ORIGINAL}/modules`)) if (name !== "🖍️draw") await symlink(`${ORIGINAL}/modules/${name}`, `${root}modules/${name}`);
  for (const name of await readdir(from)) if (name !== "🌉️bridge.js") await symlink(`${from}/${name}`, `${to}/${name}`);
  let bridge = await readFile(`${from}/🌉️bridge.js`, "utf8");
  if (loan) {
    if (bridge.split(LOANED).length !== 2) throw Error("LOAN: the loan line was not found exactly once");
    bridge = bridge.replace(LOANED, `fuel: BigInt(Math.min(turn.budgetFuel, ${Number(loan)})), deadlineUs: turn.deadlineUs`);
  }
  if (process.env.PROBE === "clock") {
    const at = '"./🟨️.js": recorder ? recorder.host(hostShim) : hostShim })';
    if (bridge.split(at).length !== 2) throw Error("PROBE: the instantiation line was not found exactly once");
    bridge = bridge.replace(at, '"./🟨️.js": recorder ? recorder.host(hostShim) : hostShim }))').replace("{ ...factory.wasiImports, " + at.replace(" })", " }))"), "__probeClocks({ ...factory.wasiImports, " + at.replace(" })", " }))")) + `
/** 🕰️ Bench only: counts every clock import the guest calls; FROZEN=0 and STEP let the guest's monotonic clock advance by STEP ns a call. */
function __probeClocks(imports) {
  const seen = (globalThis.__clocks ??= new Map());
  const wrap = (name, held) => (...args) => {
    let value = held(...args);
    const step = Number(process.env.CLOCK_STEP_NS ?? 0);
    if (step && name.endsWith("monotonic-clock.now")) value = (globalThis.__fake = (globalThis.__fake ?? value) + BigInt(step));
    const row = seen.get(name) ?? { calls: 0, first: value, last: value, distinct: 0 };
    row.calls++;
    if (value !== row.last) row.distinct++;
    row.last = value;
    seen.set(name, row);
    return value;
  };
  const wrapped = (space, object) => Object.fromEntries(Object.entries(object).map(([key, value]) => [key, typeof value === "function" && (space.startsWith("wasi:clocks") || /ClockUs/.test(key)) ? wrap(space + "." + key, value) : value]));
  return Object.fromEntries(Object.entries(imports).map(([space, object]) => [space, space.startsWith("wasi:clocks") || space === "./🟨️.js" ? wrapped(space, object) : object]));
}
`;
  }
  if (process.env.LEND_US) {
    const lent = "deadlineUs: this.deadlineUs, cancelled: this.#cancelled";
    if (bridge.split(lent).length !== 2) throw Error("LEND_US: the deadline line was not found exactly once");
    bridge = bridge.replace(lent, `deadlineUs: this.operationClockUs() + ${BigInt(process.env.LEND_US)}n, cancelled: this.#cancelled`);
    console.log(`variant LEND_US=${process.env.LEND_US}`);
  }
  for (const row of (set ?? "").split(";").filter(Boolean)) {
    const [key, value] = row.split("="), pattern = new RegExp(`(\\b"?${key}"?\\s*[:=]\\s*)[0-9]+n?`, "g");
    if (!bridge.match(pattern)) throw Error(`SET: ${key} is not a number in the bridge`);
    bridge = bridge.replace(pattern, `$1${value}`);
  }
  await writeFile(`${to}/🌉️bridge.js`, bridge);
  console.log(`variant ${loan ? `LOAN=${loan} ` : ""}${set ?? ""}`);
  return root.replace(/\/$/, "");
}
const PRODUCTS = await variant(process.env.SET, process.env.LOAN);
const archive = process.argv[2];
const started = performance.now(), at = () => ((performance.now() - started) / 1000).toFixed(3);
let crossing = 0, tracing = false;
const brief = (value, depth = 0) => {
  if (value instanceof Uint8Array || value instanceof ArrayBuffer) return `<${value.byteLength}B>`;
  if (typeof value === "bigint") return String(value);
  if (typeof value === "string") return value.length > 90 ? value.slice(0, 90) + "…" : value;
  if (Array.isArray(value)) return value.length > 6 || depth > 4 ? `[${value.length}]` : value.map((row) => brief(row, depth + 1));
  if (value && typeof value === "object") return depth > 4 ? "{…}" : Object.fromEntries(Object.entries(value).map(([key, row]) => [key, brief(row, depth + 1)]));
  return value;
};
const tally = { turns: 0, receipts: 0, released: [], fuel: 0, last: performance.now(), call: 0, longest: 0, copied: 0 };
/** 🧾️ Counts every crossing that carries a receipt; `TRACE=turns` prints one line for each. */
const summary = (message) => {
  const arrived = performance.now();
  if (tally.call && (message?.kind === "original-turn-receipt" || message?.kind === "result")) tally.longest = Math.max(tally.longest, arrived - tally.call);
  tally.call = message?.kind === "result" ? 0 : arrived;
  if (message?.kind === "result") tally.turns++;
  const receipt = message?.receipt ?? message?.value?.retainedReceipt;
  if (!receipt) return;
  const spent = receipt.spent ?? {}, timings = message.value?.timings;
  if (message.kind !== "result") { tally.receipts++; tally.released.push(Number(spent.releasedBytes)); tally.fuel += Number(receipt.workUnitsSpent); tally.copied += Number(spent.copiedBytes); }
  if (process.env.TRACE !== "turns") return;
  const now = performance.now(), out = ((now - tally.last) / 1000).toFixed(3), grant = receipt.input?.grant ?? {};
  tally.last = now;
  console.log(`${at()}s +${out}s ${message.kind} ${message.requestId ?? ""} grant items=${grant.maximumItems} copy=${grant.maximumCopyBytes} capacity=${grant.maximumCapacityBytes} release=${grant.maximumReleaseBytes} depth=${grant.maximumDepth} fuel=${receipt.input?.work?.fuel ?? ""} | spent items=${spent.copiedItems} copy=${spent.copiedBytes} capacity=${spent.retainedCapacityBytes} release=${spent.releasedBytes} fuel=${receipt.workUnitsSpent}${timings ? ` | polls=${timings.drivePolls} steps=${timings.driveSteps} stopped=${timings.driveStopped} status=${timings.status}` : ""}`);
};
const print = (direction, message) => { if (tracing && direction === "guest→host") summary(message); if (tracing && process.env.TRACE === "load") console.log(`${at()}s #${++crossing} ${direction} ${JSON.stringify(brief(message)).slice(0, Number(process.env.WIDTH ?? 600))}`); };
globalThis.self = globalThis;
globalThis.location = new URL(pathToFileURL(PRODUCTS + "/index.html"));
const fetched = globalThis.fetch;
globalThis.fetch = async (input, init) => {
  const url = new URL(input instanceof Request ? input.url : input, globalThis.location);
  if (url.protocol !== "file:") return fetched(input, init);
  try { return new Response(await readFile(fileURLToPath(url)), { headers: { "content-type": url.pathname.endsWith(".wasm") ? "application/wasm" : "application/octet-stream" } }); }
  catch { return new Response(null, { status: 404 }); }
};
globalThis.Worker = class {
  #thread; #listeners = new Map();
  onmessage = null; onerror = null; onmessageerror = null;
  constructor(url) {
    const source = pathToFileURL(PRODUCTS + "/modules/🧵️shard/🟨️shard-worker.js").href;
    this.#thread = new Thread(new URL("./shard.mjs", import.meta.url), { workerData: { url: source, asked: String(url) } });
    this.#thread.on("message", (data) => { if (data?.kind === "bench-memory") { tally.memory = data.bytes; return; } print("guest→host", data); this.onmessage?.({ data }); for (const listener of this.#listeners.get("message") ?? []) listener({ data }); });
    this.#thread.on("error", (error) => { console.log(`${at()}s shard error`, error); this.onerror?.({ message: error.message, error }); });
    this.#thread.unref();
  }
  postMessage(message, transfer) { if (message?.kind === "turn") tally.call = performance.now(); print("host→guest", message); this.#thread.postMessage(message, Array.isArray(transfer) ? transfer : transfer?.transfer); }
  addEventListener(type, listener) { (this.#listeners.get(type) ?? this.#listeners.set(type, new Set()).get(type)).add(listener); }
  removeEventListener(type, listener) { this.#listeners.get(type)?.delete(listener); }
  terminate() { void this.#thread.terminate(); }
};
const host = await import("./🗑️generated/host.mjs");
/** 🔁️ One more edit (a rectangle), saved, then opened by a fresh instance. */
async function roundtrip() {
  const read = async () => host.encodeDocumentArchiveBytes(await plugin.readAppDocumentArchive(instance, new AbortController().signal));
  const before = await read(), definition = (manifest.apps ?? manifest.manifest?.apps).find((row) => row.id === app);
  const viewState = { activeModeId: definition.defaultModeId ?? definition.modes?.[0]?.id, windowId: "drawing-composite", locale: "en", terminology: "native", activeWindowKindId: "drawing-composite", windowInstances: [{ id: "drawing-composite", windowKindId: "drawing-composite" }] };
  const invocation = host.encodeAppCommandInvocation("draw", definition, "addLayer", { kind: "shape:rect" });
  const began = performance.now();
  await plugin.handleCommand(instance, invocation, viewState);
  let saved = await read();
  while (saved.length === before.length && performance.now() - began < 20_000) { await new Promise((resolve) => setTimeout(resolve, 100)); saved = await read(); }
  if (saved.length === before.length) return "failed: the edit never reached the archive";
  const again = await plugin.createApp(app), opening = performance.now();
  await plugin.loadAppDocumentArchive(again, host.decodeDocumentArchiveBytes(saved), new AbortController().signal, () => {});
  return `ok: ${before.length} -> ${saved.length} B, reopened in ${((performance.now() - opening) / 1000).toFixed(2)}s`;
}
/** ⏱️ One command until the program is at rest again: its completion, then three turns without more work. */
async function command(name, args, label = name) {
  const definition = (manifest.apps ?? manifest.manifest?.apps).find((row) => row.id === app);
  const viewState = { ...globalThis.viewExtra, activeModeId: definition.defaultModeId ?? definition.modes?.[0]?.id, windowId: "drawing-composite", locale: "en", terminology: "native", activeWindowKindId: "drawing-composite", windowInstances: [{ id: "drawing-composite", windowKindId: "drawing-composite" }] };
  const completions = [];
  const stop = plugin.subscribeOperationCompletions(instance, (completion) => completions.push(completion));
  const before = { ...tally, released: tally.released.length, turns: tally.turns, fuel: tally.fuel, copied: tally.copied };
  tally.longest = 0;
  const began = performance.now();
  try {
    const response = name.startsWith("canvas") ? await plugin.handleAction(instance, JSON.stringify({ address: { pluginId: JSON.parse(host.encodeAppCommandInvocation("draw", definition, name, {})).address.owner.app.pluginId, appId: app, modeId: viewState.activeModeId, windowKindId: "drawing-composite", windowInstanceId: "drawing-composite", actionId: name }, arguments: { ...args, windowId: "drawing-composite" } }), viewState) : await plugin.handleCommand(instance, host.encodeAppCommandInvocation("draw", definition, name, args), viewState);
    const operation = response.output?.operationId ?? response.output?.operation;
    while (!completions.length && performance.now() - began < Number(process.env.OP_LIMIT_S ?? 180) * 1000) {
      if (await plugin.calmAfterLoad?.(instance, 50)) { await new Promise((resolve) => setTimeout(resolve, 20)); if (completions.length || !operation) break; }
      else await new Promise((resolve) => setTimeout(resolve, 5));
    }
    while (!(await plugin.calmAfterLoad?.(instance, 200)) && performance.now() - began < 180_000);
    const took = (performance.now() - began) / 1000;
    const released = tally.released.slice(before.released).reduce((a, b) => a + b, 0);
    const fault = completions.find((row) => row.fault)?.fault?.fault?.code;
    if (!process.env.QUIET) console.log(`OP ${label} took=${took.toFixed(2)}s turns=${tally.turns - before.turns} fuel=${tally.fuel - before.fuel} copiedMB=${((tally.copied - before.copied) / 1e6).toFixed(1)} releasedMB=${(released / 1e6).toFixed(1)} longest=${(tally.longest / 1000).toFixed(2)}s${fault ? ` fault=${fault}` : ""}`);
    for (const effect of [...(response.requestedEffects ?? []), ...completions.flatMap((row) => row.requestedEffects ?? [])]) if (effect.loadDocument) {
      const loading = performance.now(), { pack, spr } = effect.loadDocument;
      await plugin.loadAppDocumentArchive(instance, { parent_pack: Array.from(pack), parent_spr: Array.from(spr), members: [] }, new AbortController().signal, () => {});
      console.log(`OP ${label}-load took=${((performance.now() - loading) / 1000).toFixed(2)}s`);
    }
    return { response, completions };
  } finally {
    stop?.();
  }
}
const deadline = setTimeout(() => { console.log(`${at()}s BENCH LIMIT reached`); process.exit(3); }, Number(process.env.LIMIT_S ?? 120) * 1000);
const plugin = await host.loadPluginModule("draw", pathToFileURL(PRODUCTS + "/modules/🖍️draw/🌉️bridge.js").href);
console.log(`${at()}s plugin loaded`, Object.keys(plugin).length, "members");
const manifest = JSON.parse(await readFile(PRODUCTS + "/modules/🖍️draw/🔣️.json", "utf8"));
const app = process.env.APP ?? (manifest.apps ?? manifest.manifest?.apps ?? []).find((row) => row.id.endsWith("#editor"))?.id;
const instance = await plugin.createApp(app);
console.log(`${at()}s instance ${instance} of ${app}`);
if (archive) {
  tracing = true;
  const bytes = new Uint8Array(await readFile(archive));
  const report = () => { const released = tally.released.filter(Boolean); console.log(`TALLY longest-call=${(tally.longest / 1000).toFixed(2)}s turns=${tally.turns} receipts=${tally.receipts} fuel=${tally.fuel} released-total=${released.reduce((a, b) => a + b, 0)} released-max=${Math.max(0, ...released)}`); };
  try {
    let last = "";
    await plugin.loadAppDocumentArchive(instance, host.decodeDocumentArchiveBytes(bytes), new AbortController().signal, (status) => {
      const line = `${status.state} ${status.completed}/${status.total}`;
      if (line !== last) console.log(`${at()}s progress ${(last = line)}`);
    });
    console.log(`RESULT ready after ${at()}s (${bytes.length} B, ${crossing} crossings traced)`);
    if (process.env.EDIT) console.log(`ROUNDTRIP ${await roundtrip().catch((error) => `failed: ${String(error.message).slice(0, 300)}`)}`);
    report();
  } catch (error) {
    report();
    console.log(`RESULT ${error.name} after ${at()}s: ${String(error.message).slice(0, 900)}`);
  }
}
if (process.env.OPS) {
  tracing = true;
  const n = Number(process.env.OPS), side = Math.ceil(Math.sqrt(n));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${side * 20}" height="${side * 20}">${Array.from({ length: n }, (_, i) => `<rect x="${(i % side) * 20}" y="${Math.floor(i / side) * 20}" width="12" height="12" fill="#3366cc"/>`).join("")}</svg>`;
  const imported = await command("importDocument", { payload: svg, name: `n${n}.svg` }, `import-${n}`);
  const read = async () => (await plugin.readDecodedState(instance, { part: "document" }));
  const flat = (layers) => layers.flatMap((layer) => [layer.id, ...flat(layer.children ?? [])]);
  const step = async (label, work) => { try { await work(); const now = await read(); console.log(`  after ${label}: ${flat(now.layers).length} layers`); } catch (error) { console.log(`OP ${label} failed ${String(error.message).slice(0, 220)}`); } };
  const roots = async () => (await read()).layers.map((layer) => layer.id);
  const what = new Set((process.env.STEPS ?? "ungroup,duplicate,move,colour,delete,undo").split(","));
  await step("ungroup", () => command("editSelection", { operation: "ungroup", ids: ["svg"] }, `ungroup-${n}`));
  if (what.has("duplicate")) await step("duplicate", async () => command("editSelection", { operation: "duplicate", ids: await roots() }, `duplicate-${n}`));
  if (what.has("move")) await step("move", () => command("nudgeSelectionRight", {}, `move-${n}`));
  if (what.has("colour")) await step("colour", async () => command("patchLayers", { layerIds: (await roots()).slice(0, n), field: "opacity", value: "0.5" }, `patch-${n}`));
  if (what.has("delete")) await step("delete", () => command("deleteSelection", {}, `delete-${n}`));
  if (what.has("undo")) await step("undo", () => command("undo", {}, `undo-${n}`));
}
if (process.env.PICTURE) {
  tracing = true;
  const file = process.env.PICTURE, kind = file.endsWith(".png") ? "png" : "jpeg", source = await readFile(file);
  const flat = (layers) => layers.flatMap((layer) => [layer.kind, ...flat(layer.children ?? [])]);
  await command("importImage", { payload: `data:image/${kind};base64,${source.toString("base64")}`, name: `picture.${kind}` }, "import-image");
  const now = await plugin.readDecodedState(instance, { part: "document" });
  const saved = host.encodeDocumentArchiveBytes(await plugin.readAppDocumentArchive(instance, new AbortController().signal));
  console.log(`PICTURE file=${source.length}B layers=${JSON.stringify(flat(now.layers))} archive=${saved.length}B`);
  const turns = tally.turns, fuel = tally.fuel, again = await plugin.createApp(app), opening = performance.now();
  tally.longest = 0;
  let last = "";
  try {
    await plugin.loadAppDocumentArchive(again, host.decodeDocumentArchiveBytes(saved), new AbortController().signal, (status) => { last = `${status.state} ${status.completed}/${status.total}`; });
    const reopened = await plugin.readDecodedState(again, { part: "document" });
    console.log(`REOPEN ready after ${((performance.now() - opening) / 1000).toFixed(2)}s turns=${tally.turns - turns} fuel=${tally.fuel - fuel} longest=${(tally.longest / 1000).toFixed(2)}s layers=${JSON.stringify(flat(reopened.layers))}`);
  } catch (error) {
    console.log(`REOPEN ${error.name} after ${((performance.now() - opening) / 1000).toFixed(2)}s turns=${tally.turns - turns} progress=${last}: ${String(error.message).slice(0, 700)}`);
  }
}
if (process.env.PRESS) {
  const [source, count] = process.env.PRESS.split(":"), points = Number(count), tool = process.env.TOOL ?? "pencil";
  const shape = (p) => process.env.SHAPE === "line" ? [20 + (p * 700) / points, 31 + (p * 500) / points] : [20 + ((p * 3) % 700) + (p % 7), 31 + ((Math.floor(p / 233) * 9) % 500) + 40 * Math.sin(p / 11)];
  const at = (p) => shape(p * Number(process.env.EVERY ?? 1));
  const size = { width: 800, height: 800, shift: false, ctrl: false, meta: false };
  const use = (utility) => (globalThis.viewExtra = { activeUtilityId: utility, activeUtilityByWindowId: { "drawing-composite": utility } });
  const settle = async () => { while (!(await plugin.calmAfterLoad(instance, 300))) await new Promise((resolve) => setTimeout(resolve, 20)); };
  const mib = () => (tally.memory / 1048576).toFixed(0);
  if (process.env.SNAP === "off") for (const name of ["setSnapObjects", "setSnapGrid", "setGridVisible"]) await command(name, name === "setGridVisible" ? { visible: false, pressed: false } : { pressed: false }, name).catch((error) => console.log(`SETTING ${name} refused: ${String(error.message).slice(0, 120)}`)); console.log(`MEMORY before-drawing ${mib()}MiB`);
  if (source === "pencil") {
    use("pencil");
    const [x, y] = at(0), [ux, uy] = at(points - 1);
    await command("canvasPointerDown", { x, y, ...size });
    const chunk = Number(process.env.CHUNK ?? 256);
    for (let p = 1; p < points; p += chunk) { const samples = Array.from({ length: Math.min(chunk, points - p) }, (_, k) => at(p + k)), [mx, my] = samples.at(-1); await command("canvasPointerMove", { x: mx, y: my, width: 800, height: 800, samples }); }
    await command("canvasPointerUp", { x: ux, y: uy, ...size });
  } else if (source === "svgcurve") {
    const d = `M${at(0).map((v) => v.toFixed(2)).join(" ")} ` + Array.from({ length: points }, (_, p) => `C${[at(p + 0.3), at(p + 0.6), at(p + 1)].flat().map((v) => v.toFixed(2)).join(" ")}`).join(" ");
    await command("importDocument", { payload: `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><path d="${d}" fill="none" stroke="#223344" stroke-width="2"/></svg>`, name: "a.svg" }, "import");
  } else {
    const d = Array.from({ length: points }, (_, p) => `${p ? "L" : "M"}${at(p).map((v) => v.toFixed(2)).join(" ")}`).join(" ");
    await command("importDocument", { payload: `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><path d="${d}" fill="${source === "svgfill" ? "#cc8844" : "none"}" stroke="#223344" stroke-width="2"/></svg>`, name: "a.svg" }, "import");
  }
  await settle();
  await settle();
  console.log(`MEMORY after-drawing ${mib()}MiB`);
  if (process.env.SHOW_PATH) { const layer = (await plugin.readDecodedState(instance, { part: "document" })).layers[0], text = JSON.stringify(layer), kinds = {}; for (const [, kind] of text.matchAll(/"(?:kind|type|verb|op)":"([^"]+)"/g)) kinds[kind] = (kinds[kind] ?? 0) + 1; console.log(`MEMORY path bytes=${text.length} kinds=${JSON.stringify(kinds)} head=${text.slice(0, 500)}`); }
  use(tool);
  if (process.env.NEXT === "reload") {
    const saved = host.encodeDocumentArchiveBytes(await plugin.readAppDocumentArchive(instance, new AbortController().signal)), held = tally.memory;
    await plugin.loadAppDocumentArchive(instance, host.decodeDocumentArchiveBytes(saved), new AbortController().signal, () => {});
    await settle();
    console.log(`MEMORY reloaded archive=${saved.length}B +${((tally.memory - held) / 1048576).toFixed(0)}MiB`);
  }
  if (process.env.NEXT === "command") {
    const held = tally.memory, asked = performance.now();
    await command("addLayer", { kind: "shape:rect" }, "add");
    await settle();
    console.log(`PRESS command-first source=${source}:${points} addLayer all=${((performance.now() - asked) / 1000).toFixed(1)}s memory +${((tally.memory - held) / 1048576).toFixed(0)}MiB`);
  }
  const [px, py] = process.env.AT === "on" ? at(Math.floor(points / 2)) : [760, 760];
  for (const which of ["first", "second"]) {
    const held = tally.memory, asked = performance.now();
    await command("canvasPointerDown", { x: px, y: py, ...size }, "press-down");
    const down = (performance.now() - asked) / 1000, afterDown = tally.memory;
    await command("canvasPointerUp", { x: px, y: py, ...size }, "press-up");
    await settle();
    console.log(`PRESS ${which} source=${source}:${points} tool=${tool} at=${process.env.AT ?? "far"} snap=${process.env.SNAP ?? "default"} down=${down.toFixed(1)}s all=${((performance.now() - asked) / 1000).toFixed(1)}s memory before=${(held / 1048576).toFixed(0)} afterDown=+${((afterDown - held) / 1048576).toFixed(0)} after=${mib()}MiB`);
  }
}
if (process.env.UNGROUP) {
  const read = async () => (await plugin.readDecodedState(instance, { part: "document" })).layers;
  const shape = (layers) => layers.map((layer) => layer.children ? `${layer.kind}[${shape(layer.children)}]` : layer.kind).join(",");
  const rects = `<rect x="100" y="100" width="80" height="80" fill="#f00"/><rect x="220" y="100" width="80" height="80" fill="#00f"/>`;
  await command("importDocument", { payload: `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800">${process.env.UNGROUP === "flat" ? rects : `<g>${rects}</g>`}</svg>`, name: "a.svg" }, "import");
  console.log(`UNGROUP imported ${shape(await read())}`);
  globalThis.viewExtra = { activeUtilityId: "selectMarquee", activeUtilityByWindowId: { "drawing-composite": "selectMarquee" } };
  const size = { width: 800, height: 800, shift: false, ctrl: false, meta: false };
  const say = (label, outcome) => console.log(`UNGROUP ${label}: faults=${outcome.completions.flatMap((row) => row.fault ? [JSON.stringify(row.fault).slice(0, 400)] : []).join(",") || "none"} effects=${[...(outcome.response.requestedEffects ?? []), ...outcome.completions.flatMap((row) => row.requestedEffects ?? [])].map((effect) => Object.keys(effect)[0]).join(",") || "none"} output=${JSON.stringify(outcome.response.output ?? null).slice(0, 120)}`);
  for (const at of [[540, 540], [140, 140]]) {
    await command("canvasPointerDown", { x: at[0], y: at[1], ...size }, "d");
    await command("canvasPointerUp", { x: at[0], y: at[1], ...size }, "u");
    const selection = (await plugin.readLocalInteraction(instance)).state.selection;
    console.log(`UNGROUP click ${at} selection=${JSON.stringify(selection).replace(/layer-([0-9a-f]{6})[0-9a-f]+/g, "layer-$1").slice(0, 300)}`);
    if (JSON.stringify(selection) !== "{}") break;
  }
  console.log(`UNGROUP ids=${JSON.stringify((await read()).map((layer) => [layer.id.slice(0, 12), (layer.children ?? []).map((child) => child.id.slice(0, 12))]))}`);
  say("ungroup", await command("editSelection", { operation: "ungroup" }, "ungroup"));
  console.log(`UNGROUP after ${shape(await read())}`);
  say("ungroup-again", await command("editSelection", { operation: "ungroup" }, "ungroup"));
  console.log(`UNGROUP after-again ${shape(await read())}`);
}
if (process.env.GESTURES) {
  const [strokes, samples] = process.env.GESTURES.split(":").map(Number), definition = (manifest.apps ?? manifest.manifest?.apps).find((row) => row.id === app);
  const pluginId = JSON.parse(host.encodeAppCommandInvocation("draw", definition, "x", {})).address.owner.app.pluginId;
  const view = (utility) => ({ activeUtilityId: utility, activeUtilityByWindowId: { "drawing-composite": utility }, activeModeId: definition.defaultModeId ?? definition.modes?.[0]?.id, windowId: "drawing-composite", locale: "en", terminology: "native", activeWindowKindId: "drawing-composite", windowInstances: [{ id: "drawing-composite", windowKindId: "drawing-composite" }] });
  const faults = [];
  plugin.subscribeOperationCompletions(instance, (completion) => completion.fault && faults.push(completion.fault.fault?.code ?? "fault"));
  const act = async (utility, actionId, args) => {
    const began = performance.now();
    await plugin.handleAction(instance, JSON.stringify({ address: { pluginId, appId: app, modeId: view(utility).activeModeId, windowKindId: "drawing-composite", windowInstanceId: "drawing-composite", actionId }, arguments: { ...args, windowId: "drawing-composite" } }), view(utility));
    while (!(await plugin.calmAfterLoad(instance, 50)) && performance.now() - began < 90_000) await new Promise((resolve) => setTimeout(resolve, 10));
    return (performance.now() - began) / 1000;
  };
  const size = { width: 800, height: 800, shift: false, ctrl: false, meta: false };
  const gesture = async (label, utility, path) => {
    const [x, y] = path[0], [ux, uy] = path.at(-1), down = await act(utility, "canvasPointerDown", { x, y, ...size });
    const move = await act(utility, "canvasPointerMove", { x: ux, y: uy, width: 800, height: 800, samples: path.slice(1) });
    const up = await act(utility, "canvasPointerUp", { x: ux, y: uy, ...size });
    const layers = (await plugin.readDecodedState(instance, { part: "document" })).layers;
    const cubics = utility === "pencil" ? (JSON.stringify(layers.at(-1) ?? {}).match(/"kind":"cubic"/g) ?? []).length : "-";
    console.log(`GESTURE ${label} ${utility} down=${down.toFixed(2)}s move=${move.toFixed(2)}s up=${up.toFixed(2)}s memory=${(tally.memory / 1048576).toFixed(0)}MiB layers=${layers.length} cubics=${cubics}${faults.length ? ` faults=${faults.splice(0).join(",")}` : ""}`);
  };
  try {
    for (let i = 0; i < strokes; i++) await gesture(i + 1, "pencil", Array.from({ length: samples }, (_, p) => [40 + (i % 4) * 190 + (p * 150) / samples, 40 + Math.floor(i / 4) * 70 + 18 * Math.sin((p * 22) / samples + i)]));
    const drags = ["shapeRect", "shapeEllipse", "shapeRect", "shapeEllipse", "shapeRect", "shapeEllipse", "shapeRect", "shapeEllipse", "selectMarquee", "selectMarquee"];
    for (let i = 0; i < drags.length; i++) await gesture(strokes + i + 1, drags[i], [[60 + i * 40, 650], [90 + i * 40, 690], [120 + i * 40, 730]]);
    console.log("GESTURES done");
  } catch (error) {
    console.log(`GESTURES FAILED memory=${(tally.memory / 1048576).toFixed(0)}MiB: ${String(error.message).replace(/\s+/g, " ").slice(0, 300)}`);
  }
}
if (process.env.SERIES) {
  const [count, sizes] = process.env.SERIES.split(":"), sizesList = sizes.split(",").map(Number), fast = process.env.PACE === "fast";
  let points = 0;
  globalThis.viewExtra = { activeUtilityId: "pencil", activeUtilityByWindowId: { "drawing-composite": "pencil" } };
  const definition = (manifest.apps ?? manifest.manifest?.apps).find((row) => row.id === app);
  const viewState = { ...globalThis.viewExtra, activeModeId: definition.defaultModeId ?? definition.modes?.[0]?.id, windowId: "drawing-composite", locale: "en", terminology: "native", activeWindowKindId: "drawing-composite", windowInstances: [{ id: "drawing-composite", windowKindId: "drawing-composite" }] };
  const pluginId = JSON.parse(host.encodeAppCommandInvocation("draw", definition, "x", {})).address.owner.app.pluginId;
  const faults = [];
  plugin.subscribeOperationCompletions(instance, (completion) => completion.fault && faults.push(completion.fault.fault?.code ?? JSON.stringify(completion.fault).slice(0, 200)));
  const send = (actionId, args) => plugin.handleAction(instance, JSON.stringify({ address: { pluginId, appId: app, modeId: viewState.activeModeId, windowKindId: "drawing-composite", windowInstanceId: "drawing-composite", actionId }, arguments: { ...args, windowId: "drawing-composite" } }), viewState);
  const guard = (promise, what) => Promise.race([promise, new Promise((_, reject) => setTimeout(() => reject(new Error(`no answer in 30 s: ${what}`)), 30_000).unref())]);
  const at = (i, p) => [20 + ((p * 3) % 700) + (p % 7), 20 + ((i * 11) % 200) + ((Math.floor(p / 233) * 9) % 500) + 40 * Math.sin(p / 11)];
  const size = { width: 800, height: 800, shift: false, ctrl: false, meta: false };
  const act = async (actionId, args) => {
    const held = tally.memory, asked = performance.now();
    await guard(send(actionId, args), actionId);
    if (process.env.PACE === "sleep") await new Promise((resolve) => setTimeout(resolve, 1500));
    else if (!fast) { const began = performance.now(); while (!(await guard(plugin.calmAfterLoad(instance, 50), "calm")) && performance.now() - began < 30_000) await new Promise((resolve) => setTimeout(resolve, 10)); }
    if (process.env.EACH && (tally.memory > held + 2 ** 21 || performance.now() - asked > 2000)) console.log(`STEP ${actionId} memory+${((tally.memory - held) / 1048576).toFixed(0)}MiB ${((performance.now() - asked) / 1000).toFixed(1)}s`);
  };
  const layers = async () => (await guard(plugin.readDecodedState(instance, { part: "document" }), "read")).layers.length;
  const began = performance.now();
  let stroke = 0, phase = "";
  try {
    for (stroke = 1; stroke <= Number(count); stroke++) {
      points = sizesList[(stroke - 1) % sizesList.length];
      if (process.env.REST_S && stroke > 1) await new Promise((resolve) => setTimeout(resolve, Number(process.env.REST_S) * 1000));
      const [x, y] = at(stroke, 0), [ux, uy] = at(stroke, points - 1);
      phase = "down"; const pressed = performance.now(); await act("canvasPointerDown", { x, y, ...size }); const press = (performance.now() - pressed) / 1000;
      for (let p = 1; p < points; p += 256) { phase = `move@${p}`; const samples = Array.from({ length: Math.min(256, points - p) }, (_, k) => at(stroke, p + k)), [mx, my] = samples.at(-1); await act("canvasPointerMove", { x: mx, y: my, width: 800, height: 800, samples }); }
      phase = "up"; await act("canvasPointerUp", { x: ux, y: uy, ...size });
      if (faults.length) throw new Error(`completion fault ${faults[0]}`);
      if (process.env.EACH) console.log(`STROKE ${stroke} pts=${points} press=${press.toFixed(2)}s memory=${(tally.memory / 1048576).toFixed(0)}MiB layers=${await layers()} t=${((performance.now() - began) / 1000).toFixed(1)}s`);
    }
    phase = "settle";
    while (!(await guard(plugin.calmAfterLoad(instance, 200), "calm"))) await new Promise((resolve) => setTimeout(resolve, 20));
    console.log(`SERIES segments=${(await guard(plugin.readDecodedState(instance, { part: "document" }), "read")).layers.map((layer) => (JSON.stringify(layer).match(/"kind":"cubic"|"kind":"line"/g) ?? []).length).join(",")}`);
    console.log(`SERIES ok strokes=${count} layers=${await layers()} memory=${(tally.memory / 1048576).toFixed(0)}MiB t=${((performance.now() - began) / 1000).toFixed(1)}s faults=${faults.join(",")}`);
    phase = "reopen";
    const kept = host.encodeDocumentArchiveBytes(await guard(plugin.readAppDocumentArchive(instance, new AbortController().signal), "archive"));
    const fresh = await plugin.createApp(app), opening = performance.now();
    await plugin.loadAppDocumentArchive(fresh, host.decodeDocumentArchiveBytes(kept), new AbortController().signal, () => {});
    console.log(`SERIES reopened archive=${kept.length}B after=${((performance.now() - opening) / 1000).toFixed(2)}s layers=${(await plugin.readDecodedState(fresh, { part: "document" })).layers.length} memory=${(tally.memory / 1048576).toFixed(0)}MiB`);
  } catch (error) {
    console.log(`SERIES FAILED stroke=${stroke} phase=${phase} memory=${(tally.memory / 1048576).toFixed(0)}MiB t=${((performance.now() - began) / 1000).toFixed(1)}s: ${String(error.message).replace(/\s+/g, " ").slice(0, 500)}`);
    try {
      const saved = host.encodeDocumentArchiveBytes(await guard(plugin.readAppDocumentArchive(instance, new AbortController().signal), "archive"));
      console.log(`AFTER layers=${await layers()} archive=${saved.length}B`);
      const again = await plugin.createApp(app);
      await guard(plugin.loadAppDocumentArchive(again, host.decodeDocumentArchiveBytes(saved), new AbortController().signal, () => {}), "reopen");
      console.log(`AFTER reopened layers=${(await plugin.readDecodedState(again, { part: "document" })).layers.length}`);
    } catch (after) { console.log(`AFTER failed: ${String(after.message).replace(/\s+/g, " ").slice(0, 300)}`); }
  }
}
if (process.env.MAKE) {
  tracing = true;
  const [kind, x, y = "1"] = process.env.MAKE.split(":"), count = Number(x), points = Number(y);
  const stroke = (i) => `<path d="M${i % 40} ${Math.floor(i / 40) * 9} ${Array.from({ length: points }, (_, p) => `L${((p * 7 + i * 3) % 997) / 3} ${((p * 13 + i * 5) % 991) / 3}`).join(" ")}" fill="none" stroke="#223344" stroke-width="2"/>`;
  const svg = (body) => `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800">${body}</svg>`;
  const read = () => plugin.readDecodedState(instance, { part: "document" });
  const flat = (layers) => layers.flatMap((layer) => [layer.id, ...flat(layer.children ?? [])]);
  if (kind === "pencil") {
    globalThis.viewExtra = { activeUtilityId: "pencil", activeUtilityByWindowId: { "drawing-composite": "pencil" } };
    const at = (i, p) => [20 + ((p * 3) % 700) + (p % 7), 20 + i * 11 + (Math.floor(p / 233) * 9) % 500 + 40 * Math.sin(p / 11)];
    for (let i = 0; i < count; i++) {
      const size = { width: 800, height: 800 }, [x, y0] = at(i, 0);
      await command("canvasPointerDown", { x, y: y0, ...size, shift: false, ctrl: false, meta: false }, "down");
      for (let p = 1; p < points; p += 256) { const samples = Array.from({ length: Math.min(256, points - p) }, (_, k) => at(i, p + k)), [mx, my] = samples.at(-1); await command("canvasPointerMove", { x: mx, y: my, ...size, samples }, "move"); }
      const [ux, uy] = at(i, points - 1);
      await command("canvasPointerUp", { x: ux, y: uy, ...size, shift: false, ctrl: false, meta: false }, "up");
    }
  }
  if (kind === "paths") await command("importDocument", { payload: svg(Array.from({ length: count }, (_, i) => stroke(i)).join("")), name: "a.svg" }, "import");
  if (kind === "text") await command("importDocument", { payload: svg(`<text x="10" y="20" font-size="10">${"lorem ipsum dolor sit amet ".repeat(Math.ceil(count * 1024 / 27)).slice(0, count * 1024)}</text>`), name: "t.svg" }, "import");
  if (kind === "small") for (let i = 0; i < count; i++) { await command("addLayer", { kind: "shape:rect" }, `add-${i}`); }
  if (process.env.DUP) for (let i = 0; i < Number(process.env.DUP); i++) await command("editSelection", { operation: "duplicate", ids: (await read()).layers.map((layer) => layer.id).slice(0, 1) }, "duplicate");
  if (process.env.COMBINE) await command("editSelection", { operation: "combinePaths", ids: (await read()).layers.flatMap((layer) => layer.kind === "group" || layer.kind === "layer" ? (layer.children ?? []).map((child) => child.id) : [layer.id]) }, "combine");
  const saved = host.encodeDocumentArchiveBytes(await plugin.readAppDocumentArchive(instance, new AbortController().signal));
  if (process.env.KEEP) await writeFile(process.env.KEEP, saved);
  console.log(`MADE ${process.env.MAKE} dup=${process.env.DUP ?? 0} layers=${flat((await read()).layers).length} archive=${saved.length}B`);
  const again = await plugin.createApp(app), opening = performance.now();
  let count0 = -1, since = performance.now(), still = 0, phase = "";
  try {
    await plugin.loadAppDocumentArchive(again, host.decodeDocumentArchiveBytes(saved), new AbortController().signal, (status) => {
      const at = performance.now();
      still = Math.max(still, at - since);
      if (status.completed !== count0) { count0 = status.completed; since = at; }
    });
    console.log(`REOPEN ready after ${((performance.now() - opening) / 1000).toFixed(2)}s stillest=${(still / 1000).toFixed(2)}s`);
  } catch (error) {
    phase = /phase=([A-Za-z]+) target/.exec(String(error.message))?.[1] ?? "";
    console.log(`REOPEN ${error.name} after ${((performance.now() - opening) / 1000).toFixed(2)}s ${phase} ${String(error.message).replace(/\[grant=.*/s, "").slice(150, 420)}`);
  }
}
clearTimeout(deadline);
process.exit(0);
