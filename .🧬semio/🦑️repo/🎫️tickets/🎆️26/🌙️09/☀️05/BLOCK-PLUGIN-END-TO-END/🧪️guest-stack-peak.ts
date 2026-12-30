/** 🧗️ Release gate: the high-water mark of the guest's 8 MiB shadow stack on a built site, after each user step.
 *
 * The script serves the site folder itself on a loopback port and puts a hook in front of the shard worker's script on
 * delivery; the folder is not changed. The hook reads the stack pointer's initial value from each module (first defined
 * mutable i32 global; with stack-first that is the lowest 8 MiB), adds an export of that global to the delivered bytes,
 * and keeps every memory the modules export. Over a BroadcastChannel `fill` paints from address 0 up to 4 KiB below the
 * present stack pointer, outside any call, and `read` returns the lowest overwritten address. Every step is filled
 * before and read after, so each figure is that step's own peak; the boot line is the peak since instantiation.
 * A peak above 4 MiB, a memory trap, a step the shell leaves unanswered, or an unmeasured step fails the run. A step
 * whose control the site does not offer is reported as "not in this build". Steps and traps without painting:
 * `SEMIO_STACK_PROBE=watch`; the site as it is: `SEMIO_STACK_PROBE=off`.
 *
 * One run measures one editor in one browser with one page.
 *
 * Run: `repo capacity run --memory=1536 --cpu=2 -- bun 🧪️guest-stack-peak.ts <site folder> <block2d|block3d|block5d> [boot]`
 */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { chromium, type Page } from "playwright";

const site = resolve(process.argv[2] ?? "");
const only = process.argv[3];
const bootOnly = process.argv[4] === "boot";
const probe = process.env.SEMIO_STACK_PROBE ?? "paint";
const rawBrep = process.env.SEMIO_STACK_BREP === "1";
if (rawBrep && (bootOnly || probe !== "paint" || !["block3d", "block5d"].includes(only ?? ""))) throw new Error("SEMIO_STACK_BREP requires block3d or block5d, painted full run");
const LIMIT = 4 * 1024 * 1024;
const STACK = 8 * 1024 * 1024;
const out = join(import.meta.dirname, "🗑️generated", "guest-stack-peak");
await mkdir(out, { recursive: true });

const editors = [
  { route: "block2d", group: "Handles", add: "Add Handle", surface: "board", other: "Hexagonal Cut Concrete Forest Right" },
  { route: "block3d", group: "Vortices", add: "Add Vortex", surface: "world", other: "Nakagin Capsule" },
  { route: "block5d", group: "Grips", add: "Add Grip", surface: "world", other: "Nakagin Capsule" },
].filter((editor) => editor.route === only);
if (editors.length !== 1 || !["paint", "watch", "off"].includes(probe)) throw new Error("name one editor: block2d, block3d or block5d; SEMIO_STACK_PROBE is paint, watch or off");

const hook = `;(() => {
  if (self.__semioStackProbe) return;
  self.__semioStackProbe = true;
  const PAINTS = ${probe === "paint"}, HASH = ${rawBrep};
  const PAINT = 0xa5a5a5a5, SAFE = 4096, NAME = "__semio_stack_pointer";
  const held = [], known = new WeakMap();
  const channel = new BroadcastChannel("semio-stack-probe");
  const number = (value) => { const out = []; do { let byte = value % 128; value = Math.floor(value / 128); out.push(value ? byte | 128 : byte); } while (value); return out; };
  const instrument = (source) => {
    const u = source instanceof Uint8Array ? source : ArrayBuffer.isView(source) ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : new Uint8Array(source);
    let at = 8, imported = 0, top = 0, exports = null;
    const leb = () => { let value = 0, shift = 0, byte; do { byte = u[at++]; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128); return value; };
    const skip = () => { const length = leb(); at += length; };
    const limits = () => { const flags = leb(); leb(); if (flags & 1) leb(); };
    while (at < u.length) {
      const start = at, id = u[at++], size = leb(), body = at, next = at + size;
      if (id === 2) for (let count = leb(); count > 0; count--) {
        skip(); skip();
        const kind = u[at++];
        if (kind === 0) leb();
        else if (kind === 1) { at++; limits(); }
        else if (kind === 2) limits();
        else if (kind === 3) { at += 2; imported++; }
        else { at++; leb(); }
      }
      if (id === 6 && leb() > 0 && u[at] === 0x7f && u[at + 1] === 1 && u[at + 2] === 0x41) { at += 3; top = leb(); }
      if (id === 7) exports = { start, body, next };
      at = next;
    }
    if (!exports || top < 1024 * 1024) return { bytes: u, top: 0 };
    at = exports.body;
    const count = leb();
    const name = [...new TextEncoder().encode(NAME)];
    const payload = [...number(count + 1)];
    const entry = [...number(name.length), ...name, 3, ...number(imported)];
    const rest = u.subarray(at, exports.next);
    const length = payload.length + rest.length + entry.length;
    const head = [7, ...number(length), ...payload];
    const bytes = new Uint8Array(exports.start + head.length + rest.length + entry.length + (u.length - exports.next));
    bytes.set(u.subarray(0, exports.start), 0);
    bytes.set(head, exports.start);
    bytes.set(rest, exports.start + head.length);
    bytes.set(entry, exports.start + head.length + rest.length);
    bytes.set(u.subarray(exports.next), exports.start + head.length + rest.length + entry.length);
    return { bytes, top };
  };
  const paint = (entry) => { if (PAINTS) new Uint32Array(entry.memory.buffer, 0, Math.max(0, entry.pointer.value - SAFE) >>> 2).fill(PAINT); };
  const peak = (entry) => {
    const words = new Uint32Array(entry.memory.buffer, 0, entry.top / 4);
    let at = 0;
    while (at < words.length && words[at] === PAINT) at++;
    return entry.top - at * 4;
  };
  const keep = (module, instance) => {
    const meta = known.get(module);
    const pointer = instance.exports[NAME];
    if (!meta || !pointer) return;
    const { top, digest } = meta;
    for (const value of Object.values(instance.exports)) {
      if (!(value instanceof WebAssembly.Memory) || value.buffer.byteLength < top || held.some((entry) => entry.memory === value)) continue;
      const entry = { memory: value, top, pointer, digest };
      held.push(entry);
      paint(entry);
    }
  };
  const compile = WebAssembly.compile.bind(WebAssembly);
  const build = async (source) => {
    const original = source instanceof Uint8Array ? source : ArrayBuffer.isView(source) ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : new Uint8Array(source);
    const digest = HASH ? Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", Uint8Array.from(original))), byte => byte.toString(16).padStart(2, "0")).join("") : null;
    const { bytes, top } = instrument(original); const module = await compile(bytes); if (top) known.set(module, { top, digest }); return module;
  };
  WebAssembly.compile = build;
  WebAssembly.compileStreaming = async (source) => build(await (await source).arrayBuffer());
  const instantiate = WebAssembly.instantiate.bind(WebAssembly);
  WebAssembly.instantiate = async (source, imports) => {
    const module = source instanceof WebAssembly.Module ? source : await build(source);
    const instance = await instantiate(module, imports);
    keep(module, instance);
    return source instanceof WebAssembly.Module ? instance : { module, instance };
  };
  WebAssembly.instantiateStreaming = async (source, imports) => WebAssembly.instantiate(await (await source).arrayBuffer(), imports);
  WebAssembly.Instance = new Proxy(WebAssembly.Instance, { construct(target, args) { const instance = Reflect.construct(target, args); keep(args[0], instance); return instance; } });
  channel.onmessage = (event) => {
    if (event.data === "fill") held.forEach(paint);
    if (event.data === "fill" || event.data === "read") channel.postMessage({ peaks: event.data === "read" ? held.map((entry) => ({ peak: peak(entry), top: entry.top, memory: entry.memory.buffer.byteLength, digest: entry.digest })) : [] });
  };
})();
`;

const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".mjs": "text/javascript; charset=utf-8", ".json": "application/json", ".css": "text/css", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".ico": "image/x-icon", ".png": "image/png", ".woff2": "font/woff2" };
const WORKER = "/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
let hooked = 0;
const servedWasm: Record<string, string> = {};

/** 🏠️ The site folder on a loopback port, with the hook in front of the delivered shard worker. */
async function serve(): Promise<{ url: URL; close: () => void }> {
  const server = createServer(async (request, response) => {
    try {
      let path = decodeURIComponent(new URL(request.url ?? "/", "http://site").pathname);
      if (path.endsWith("/")) path += "index.html";
      const file = normalize(join(site, path));
      if (!file.startsWith(site + sep)) throw new Error("outside the site");
      let body: Buffer | string = await readFile(file);
      if (rawBrep && path.endsWith(".wasm")) servedWasm[path] = createHash("sha256").update(body).digest("hex");
      if (path === WORKER && probe !== "off") {
        hooked++;
        body = hook + body.toString("utf8");
      }
      response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream", "cache-control": "no-store" });
      response.end(body);
    } catch {
      response.writeHead(404);
      response.end();
    }
  });
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  return { url: new URL(`http://127.0.0.1:${(server.address() as { port: number }).port}/`), close: () => server.close() };
}

type Reading = { peak: number; top: number; memory: number; digest: string | null };

/** 📟️ Asks every hooked worker to paint (`fill`) or to report its peaks (`read`). */
async function ask(page: Page, question: "fill" | "read"): Promise<Reading[]> {
  return page.evaluate((question) => new Promise<Reading[]>((resolve) => {
    const channel = new BroadcastChannel("semio-stack-probe");
    const readings: Reading[] = [];
    channel.onmessage = (event) => { if (event.data.peaks) readings.push(...event.data.peaks); };
    channel.postMessage(question);
    setTimeout(() => { channel.close(); resolve(readings); }, 1500);
  }), question);
}

/** 🚫️ A control this build of the site does not have. */
class NotInBuild extends Error {}

async function ready(page: Page): Promise<void> {
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(2500);
}

async function menu(page: Page, top: string, item: RegExp): Promise<void> {
  await page.getByRole("menuitem", { name: top, exact: true }).click();
  const entry = page.getByRole("menuitem", { name: item }).first();
  if (!(await entry.waitFor({ timeout: 3000 }).then(() => true, () => false))) throw new NotInBuild(`${top} has no ${item.source}`);
  await entry.click({ timeout: 8000 });
  await page.waitForTimeout(600);
}

async function inspection(page: Page): Promise<void> {
  const name = page.getByRole("textbox", { name: "Name", exact: true });
  for (let press = 0; press < 2 && (await name.count()) === 0; press++) {
    await page.getByRole("button", { name: "Inspection", exact: true }).first().click();
    await page.waitForTimeout(600);
  }
}

async function rename(page: Page, value: string): Promise<void> {
  await inspection(page);
  await page.getByRole("textbox", { name: "Name", exact: true }).first().click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(value);
  await page.keyboard.press("Tab");
  await page.waitForTimeout(2000);
}

async function surfaceBox(page: Page, editor: (typeof editors)[number]) {
  const surface = page.locator(`[data-surface-id="window:${editor.route}-${editor.surface}"]`).first();
  const box = await surface.boundingBox();
  if (!box) throw new Error(`no ${editor.surface} surface`);
  return { surface, box };
}

async function switchExample(page: Page, option: string): Promise<void> {
  await page.getByRole("combobox", { name: "Example" }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
  await page.waitForTimeout(4000);
}

async function hover(page: Page, editor: (typeof editors)[number], milliseconds: number): Promise<void> {
  const brush = page.getByRole("button", { name: /brush/iu }).first();
  if (await brush.count()) await brush.click();
  const { surface, box } = await surfaceBox(page, editor);
  let previewed = editor.surface !== "world";
  const started = Date.now();
  for (let turn = 0; Date.now() - started < milliseconds; turn++) {
    await page.mouse.move(box.x + box.width * (0.5 + 0.2 * Math.cos(turn / 7)), box.y + box.height * (0.5 + 0.2 * Math.sin(turn / 5)));
    await page.waitForTimeout(40);
    previewed ||= turn % 10 === 9 && ((await surface.getAttribute("data-vortex-hits")) ?? "").includes("__brush_preview__");
  }
  const select = page.getByRole("button", { name: /^Select$/u }).first();
  if (await select.count()) await select.click();
  if (!previewed) throw new Error("the surface brush showed no preview, so the hover never reached the guest");
}

/** 🕹️ Selects the last connection point and drags it by the gizmo's X handle. */
async function gizmo(page: Page, editor: (typeof editors)[number]): Promise<void> {
  if (editor.surface !== "world") throw new NotInBuild("no gizmo on a board editor");
  const { surface, box } = await surfaceBox(page, editor);
  const read = async <T>(name: string) => JSON.parse((await surface.getAttribute(name)) || "[]") as T;
  const points = await read<{ sx: number; sy: number }[]>("data-vortex-hits");
  if (!points.length) throw new Error("no pickable connection point");
  let handle: { kind: string; sx: number; sy: number } | undefined;
  for (const point of points.slice(0, 6)) {
    await page.mouse.click(box.x + point.sx, box.y + point.sy);
    await page.waitForTimeout(1500);
    handle = (await read<{ kind: string; sx: number; sy: number }[]>("data-gumball-hits")).find((entry) => entry.kind === "moveX");
    if (handle) break;
  }
  if (!handle) throw new Error("no gizmo handle is shown after clicking six connection points");
  const before = await surface.getAttribute("data-vortices-json");
  await page.mouse.move(box.x + handle.sx, box.y + handle.sy);
  await page.mouse.down();
  await page.mouse.move(box.x + handle.sx + 80, box.y + handle.sy + 20, { steps: 20 });
  await page.mouse.up();
  await page.waitForTimeout(2000);
  if ((await surface.getAttribute("data-vortices-json")) === before) throw new Error("the gizmo drag moved nothing");
}

/** 🕸️ A wavy sheet written as a Wavefront OBJ of about 20 MB. */
function wavyObj(grid: number): string {
  const lines: string[] = [];
  for (let row = 0; row <= grid; row++) for (let column = 0; column <= grid; column++) {
    const [x, y] = [(column / grid) * 8 - 4, (row / grid) * 8 - 4];
    lines.push(`v ${x.toFixed(6)} ${y.toFixed(6)} ${(2.5 + 1.5 * Math.sin(x * 2) * Math.cos(y * 2)).toFixed(6)}`);
  }
  for (let row = 0; row < grid; row++) for (let column = 0; column < grid; column++) {
    const corner = row * (grid + 1) + column + 1;
    lines.push(`f ${corner} ${corner + 1} ${corner + grid + 2}`, `f ${corner} ${corner + grid + 2} ${corner + grid + 1}`);
  }
  return `${lines.join("\n")}\n`;
}

const tetraPath = "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio";
const tetraHash = "f36e76ceac0f3fe7aa688f7f2ec3adfdb6e7286c6de4eb470538bc5d0c81be20";
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const brepEvidence: Record<string, unknown> = {};
async function importTetra(page: Page, editor: (typeof editors)[number]): Promise<void> {
  const pack = await readFile(tetraPath);
  if (pack.length !== 968 || sha256(pack) !== tetraHash) throw new Error("tetra Pack does not match the fixed test receipt");
  const name = Buffer.from("Tetra", "utf8"), header = Buffer.alloc(13);
  header.write("SBRP", 0, "ascii"); header.set([1, 2, 2], 4); header.writeUInt16LE(name.length, 7); header.writeUInt32LE(pack.length, 9);
  const carrier = Buffer.concat([header, name, pack]);
  const tab = page.getByRole("tab", { name: "World", exact: true }); if (await tab.isVisible()) await tab.click();
  const { surface } = await surfaceBox(page, editor);
  const old = JSON.parse((await surface.getAttribute("data-meshes-json")) ?? "[]") as {url: string}[];
  await surface.focus(); await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill("Import Semio BRep");
  const command = dialog.locator('[data-command-item-id$=".openImportBrep"]');
  await command.waitFor({ timeout: 15_000 }).catch(() => { throw new Error("candidate lacks the capability-qualified openImportBrep command"); });
  const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true }).waitFor({ state: "visible", timeout: 8_000 }).then(() => true, () => false);
  await command.click();
  const first = await Promise.race([chooser.then(value => ({ value })), blocked.then(retry => ({ retry }))]);
  if ("retry" in first && first.retry) await page.getByRole("button", { name: "Try again", exact: true }).click();
  const picked = "value" in first ? first.value : await chooser;
  if (!/(^|,)\.sbrep(,|$)/u.test((await picked.element().getAttribute("accept")) ?? "")) throw new Error("picker does not accept .sbrep");
  await picked.setFiles({ name: "Tetra.sbrep", mimeType: "application/octet-stream", buffer: carrier });
  const selector = `[data-surface-id="window:${editor.route}-world"]`;
  await page.waitForFunction(({ selector, old }) => {
    const node = document.querySelector(selector); const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]");
    const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]");
    return meshes.some((mesh: {id:string,url:string}) => !old.includes(mesh.url) && mesh.url.startsWith("data:model/gltf-binary;base64,") && instances.some((instance: {meshId:string}) => instance.meshId === mesh.id));
  }, { selector, old: old.map(row => row.url) }, { timeout: 90_000 });
  const rows = JSON.parse((await surface.getAttribute("data-meshes-json")) ?? "[]") as {url: string}[];
  const added = rows.filter(row => !old.some(prior => prior.url === row.url) && row.url.startsWith("data:model/gltf-binary;base64,"));
  if (added.length !== 1) throw new Error(`expected one new GLB, received ${added.length}`);
  const bytes = Buffer.from(added[0].url.split(",")[1], "base64");
  if (bytes.toString("ascii", 0, 4) !== "glTF" || bytes.readUInt32LE(4) !== 2 || bytes.readUInt32LE(8) !== bytes.length) throw new Error("preview has invalid GLB header");
  const end = 20 + bytes.readUInt32LE(12); const gltf = JSON.parse(bytes.toString("utf8", 20, end));
  const view = gltf.bufferViews[gltf.extensions?.SEMIO_brep?.bufferView];
  if (!gltf.extensionsUsed?.includes("SEMIO_brep") || !view || view.buffer !== 0 || bytes.toString("ascii", end + 4, end + 8) !== "BIN\0" || gltf.accessors[gltf.meshes[0].primitives[0].indices].count !== 12) throw new Error("preview has no four-triangle SEMIO_brep attachment");
  const at = end + 8 + (view.byteOffset ?? 0);
  if (at + view.byteLength > bytes.length || !bytes.subarray(at, at + view.byteLength).equals(carrier)) throw new Error("preview attachment differs from the original carrier");
  brepEvidence[editor.route] = { stage: "original-picker-published", packBytes: pack.length, packSha256: sha256(pack), carrierBytes: carrier.length, carrierSha256: sha256(carrier), glbBytes: bytes.length, glbSha256: sha256(bytes), triangles: 4 };
}

const scratch = await mkdtemp(join(out, "scratch-"));
const obj = join(scratch, "wavy.obj");
if (only === "block3d" && !bootOnly) await writeFile(obj, wavyObj(520));
const mebibytes = (bytes: number) => `${(bytes / 1024 / 1024).toFixed(2)} MiB`;
const report: { editor: string; step: string; peak: number | null; note: string; measurements?: Reading[] }[] = [];
const failures: string[] = [];
const methods: Record<string, string> = {};
try {
  for (const editor of editors) {
    const browser = await chromium.launch({ channel: "chrome", args: ["--renderer-process-limit=1"] });
    try {
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true, serviceWorkers: "block" });
      const server = await serve();
      const page = await context.newPage();
      const traps: string[] = [];
      const watch = (text: string) => { if (/memory access out of bounds|call stack size exceeded|unreachable executed/iu.test(text)) traps.push(text.slice(0, 300)); };
      page.on("console", (message) => watch(message.text()));
      page.on("pageerror", (error) => watch(error.message));
      page.on("crash", () => traps.push("page crashed"));
      let measured = false;
      const step = async (name: string, run: () => Promise<void>): Promise<void> => {
        if (bootOnly && name !== "boot") return;
        let note = "";
        let absent = false;
        if (name !== "boot" && probe === "paint") await ask(page, "fill").catch(() => []);
        try { await run(); } catch (error) {
          absent = error instanceof NotInBuild;
          note = absent ? `not in this build: ${(error as Error).message}` : `step not done: ${(error as Error).message.split("\n").filter((line) => !/^\s*$/u.test(line)).slice(0, 4).join(" ").slice(0, 300)}`;
          if (!absent) await page.screenshot({ path: join(out, `${editor.route}-${name.replace(/[^a-z0-9]+/giu, "-")}.png`) }).catch(() => {});
        }
        for (let press = 0; press < 3 && (await page.getByRole("menu").count().catch(() => 0)); press++) await page.keyboard.press("Escape");
        if (await page.getByText(/has not answered/u).count().catch(() => 0)) note = `step not done: the shell reports an unanswered command. ${note}`;
        const readings = probe === "paint" ? await ask(page, "read").catch(() => []) : [];
        measured ||= readings.length > 0;
        const peak = readings.length ? Math.max(...readings.map((entry) => entry.peak)) : null;
        const wrongStack = readings.filter((entry) => entry.top !== STACK);
        if (wrongStack.length) note += ` stack top ${wrongStack.map((entry) => entry.top).join(", ")} instead of ${STACK}`;
        if (traps.length) note += ` trap: ${traps[0]}`;
        if (rawBrep && name === "raw tetra BRep picker" && readings.some(entry => !entry.digest)) note = `step not done: measured module lacks original digest. ${note}`;
        if (rawBrep && name === "raw tetra BRep picker" && brepEvidence[editor.route]) Object.assign(brepEvidence[editor.route] as object, { measuredMemories: readings });
        report.push({ editor: editor.route, step: name, peak, note: note.trim(), ...(rawBrep ? { measurements: readings } : {}) });
        const failed = traps.length > 0 || note.startsWith("step not done") || (!absent && probe === "paint" && peak === null) || (peak !== null && peak > LIMIT);
        console.log(`${failed ? "FAIL" : absent ? "SKIP" : "PASS"} ${editor.route} ${name}: ${peak === null ? "not measured" : mebibytes(peak)}${note ? ` (${note.trim()})` : ""}`);
        if (failed) failures.push(`${editor.route} ${name}`);
        traps.length = 0;
      };
      await step("boot", async () => {
        const response = await page.goto(new URL(`/${editor.route}/`, server.url).href);
        if (!response?.ok()) throw new Error(`HTTP ${response?.status()}`);
        await ready(page);
      });
      if (rawBrep) await step("raw tetra BRep picker", () => importTetra(page, editor));
      await step("switch example", () => switchExample(page, editor.other));
      await step("switch back", () => switchExample(page, "Hexagonal Cut Concrete Forest Left"));
      if (editor.surface === "world") await step("hover 10 s with the surface brush", () => hover(page, editor, 10_000));
      await step("add connection point", () => menu(page, "Actions", new RegExp(`${editor.add}$`, "u")));
      await step("move by gizmo", () => gizmo(page, editor));
      await step("rename", () => rename(page, "Renamed name"));
      await step("undo", () => menu(page, "Edit", /^Undo/u));
      await step("redo", () => menu(page, "Edit", /^Redo/u));
      if (editor.route === "block3d" && !bootOnly) await step(`import a ${mebibytes((await stat(obj)).size)} mesh`, async () => {
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /Import Mesh…/u)]);
        const { surface } = await surfaceBox(page, editor);
        const meshes = await surface.getAttribute("data-meshes-json");
        await chooser.setFiles(obj);
        await page.locator('[role="progressbar"], progress').first().waitFor({ state: "hidden", timeout: 300_000 }).catch(() => {});
        await page.waitForTimeout(8000);
        if ((await surface.getAttribute("data-meshes-json")) === meshes) throw new Error(`the imported mesh is not shown: ${(await page.getByRole("status").allTextContents()).filter(Boolean).join(" | ").slice(0, 200)}`);
      });
      await step("export", async () => {
        const [download] = await Promise.all([page.waitForEvent("download", { timeout: 60_000 }), menu(page, "File", /^Export Document$/u)]);
        await download.saveAs(join(scratch, download.suggestedFilename()));
      });
      if (probe !== "paint") methods[editor.route] = `probe ${probe}: no peaks, steps and traps only`;
      else if (measured) methods[editor.route] = `shadow stack painted and read (${hooked} worker script hooked)`;
      else if (bootOnly) methods[editor.route] = `no guest memory reached (${hooked} worker script hooked)`;
      else {
        methods[editor.route] = `no guest memory reached (${hooked} worker script hooked): 200 repetitions watched for traps`;
        await step("200 repetitions of hover, rename, undo and redo", async () => {
          for (let turn = 0; turn < 200 && !traps.length; turn++) {
            await hover(page, editor, 200);
            await rename(page, `Repeat ${turn}`);
            await menu(page, "Edit", /^Undo/u);
            await menu(page, "Edit", /^Redo/u);
          }
        });
      }
      server.close();
    } finally {
      await browser.close();
    }
  }
} finally {
  await rm(scratch, { recursive: true, force: true });
}
const receiptSha256 = process.env.SEMIO_STACK_RECEIPT ? sha256(await readFile(process.env.SEMIO_STACK_RECEIPT)) : null;
const reportName = [only, probe, receiptSha256?.slice(0, 12)].filter(Boolean).join("-") + ".json";
await writeFile(join(out, reportName), JSON.stringify({ site, siteIndexSha256: sha256(await readFile(join(site, only!, "index.html"))), receiptSha256, servedWasm, brepEvidence, limit: LIMIT, methods, report, failures }, null, 2));
console.log(JSON.stringify(methods, null, 2));
console.log(failures.length ? `FAILED: ${failures.join("; ")}` : "all steps within 4 MiB without a trap");
process.exit(failures.length ? 1 : 0);
