import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Locator, type Page } from "playwright";

if (process.argv[2] === "--help") {
  console.log("Usage: bun 🧪️mesh-picker-smoke.ts <loopback-release-origin> [chromium-channel]");
  process.exit(0);
}
const ticket = dirname(fileURLToPath(import.meta.url));
const format = process.env.SEMIO_MESH_PICK_FORMAT ?? "obj";
assert.ok(["glb", "gltf", "obj", "stl", "ply"].includes(format));
const generated = join(ticket, "🗑️generated", "mesh-formats");
const fixture = format === "obj" ? join(ticket, "🧪️smoke-triangle.obj") : join(generated, `triangle.${format}`);
const invalid = format === "obj" ? join(ticket, "🧪️smoke-invalid.obj") : join(generated, `invalid.${format}`);
const editors = [
  { route: "block3d", world: "window:block3d-world" },
  { route: "block5d", world: "window:block5d-world" },
];

type Mesh = { id: string; url: string };
type Instance = { id: string; meshId: string };
type Scene = { meshes: Mesh[]; instances: Instance[] };
async function scene(page: Page, selector: string): Promise<Scene> {
  return page.locator(selector).first().evaluate(node => {
    const meshes = node.getAttribute("data-meshes-json");
    const instances = node.getAttribute("data-instances-json");
    if (meshes === null || instances === null) throw new Error("World3d scene membership unavailable");
    return { meshes: JSON.parse(meshes), instances: JSON.parse(instances) };
  });
}

/** 🧊️ Verify the returned GLB contains the source triangle, independently of its data URL name. */
function checkTriangle(url: string): void {
  const match = /^data:model\/gltf-binary;base64,(.+)$/u.exec(url);
  assert.ok(match, "imported mesh must be an embedded GLB");
  const bytes = Buffer.from(match[1]!, "base64");
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  let at = 12, json: any, bin: Buffer | undefined;
  while (at + 8 <= bytes.length) {
    const length = bytes.readUInt32LE(at), type = bytes.readUInt32LE(at + 4);
    at += 8;
    assert.ok(at + length <= bytes.length);
    const chunk = bytes.subarray(at, at + length);
    if (type === 0x4e4f534a) json = JSON.parse(chunk.toString("utf8").trim());
    if (type === 0x004e4942) bin = chunk;
    at += length;
  }
  assert.equal(at, bytes.length);
  assert.ok(json, "GLB JSON chunk");
  const primitives = json.meshes.flatMap((mesh: any) => mesh.primitives);
  assert.equal(primitives.length, 1);
  const accessor = json.accessors[primitives[0].attributes.POSITION];
  assert.equal(accessor.componentType, 5126);
  assert.equal(accessor.type, "VEC3");
  assert.equal(accessor.count, 3);
  const view = json.bufferViews[accessor.bufferView];
  assert.equal(view.buffer, 0);
  const uri = json.buffers[view.buffer].uri;
  const inline = typeof uri === "string" ? /^data:[^,]*;base64,(.+)$/u.exec(uri) : null;
  const storage = uri === undefined ? bin : inline && Buffer.from(inline[1]!, "base64");
  assert.ok(storage, "The GLB supplies its position buffer internally.");
  const offset = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
  const stride = view.byteStride ?? 12;
  const points = Array.from({ length: 3 }, (_, i) => Array.from({ length: 3 }, (_, j) => storage.readFloatLE(offset + i * stride + j * 4)));
  const canonical = (rows: number[][]) => rows.map(row => row.map(n => Math.abs(n) < 1e-6 ? 0 : n).join(",")).sort();
  const thirdPoint = format === "stl" || format === "ply" ? [0, 0, -1] : [0, 1, 0];
  assert.deepEqual(canonical(points), canonical([[0, 0, 0], [2, 0, 0], thirdPoint]));
}

/** 📂️ Invoke the real localized shell command and intercept its native file chooser. */
async function pick(page: Page, surface: Locator, path: string): Promise<void> {
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]:visible, [data-semio-browser-document-opening]:visible").first().waitFor({ state: "hidden", timeout: 45_000 });
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill("Import");
  const command = dialog.locator("[data-command-item-id$=\".openImportSnapshot\"]");
  await command.waitFor({ state: "visible" });
  assert.equal(await command.getAttribute("role"), "option");
  assert.equal(await command.getAttribute("aria-label"), "Import");
  const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true }).waitFor({ state: "visible", timeout: 8_000 }).then(() => true, () => false);
  await command.click();
  const first = await Promise.race([chooser.then(value => ({ kind: "chooser" as const, value })), blocked.then(value => ({ kind: "blocked" as const, value }))]);
  if (first.kind === "blocked" && first.value) await page.getByRole("button", { name: "Try again", exact: true }).click();
  await (first.kind === "chooser" ? first.value : await chooser).setFiles(path);
}

if (process.argv[2] === "--self-check") {
  assert.equal(readFileSync(join(ticket, "🧪️smoke-triangle.obj"), "utf8"), "v 0 0 0\nv 2 0 0\nv 0 1 0\nf 1 2 3\n");
  const body = Buffer.alloc(36);
  [0,0,0,2,0,0,0,1,0].forEach((value, index) => body.writeFloatLE(value, index * 4));
  const document = { asset: { version: "2.0" }, buffers: [{ byteLength: body.length }], bufferViews: [{ buffer: 0, byteLength: body.length }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }], meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }] };
  const json = Buffer.from(JSON.stringify(document));
  const padded = Buffer.concat([json, Buffer.alloc((4 - json.length % 4) % 4, 0x20)]);
  const glb = Buffer.alloc(12 + 8 + padded.length + 8 + body.length);
  glb.write("glTF", 0); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8);
  glb.writeUInt32LE(padded.length, 12); glb.writeUInt32LE(0x4e4f534a, 16); padded.copy(glb, 20);
  const binary = 20 + padded.length; glb.writeUInt32LE(body.length, binary); glb.writeUInt32LE(0x004e4942, binary + 4); body.copy(glb, binary + 8);
  checkTriangle(`data:model/gltf-binary;base64,${glb.toString("base64")}`);
  assert.throws(() => checkTriangle("data:model/gltf-binary;base64,Z2xURg=="));
  console.log("Smoke fixture and independent GLB assertion passed; no browser execution");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname), "use the local official release");
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  for (const editor of editors) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const diagnosticAsset = process.env.SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET;
    if (diagnosticAsset) {
      await page.route(new URL(`/assets/${diagnosticAsset}`, origin).href, async route => {
        const response = await route.fetch();
        const source = await response.text();
        const startMarker = 'if(Vt==="openImportSnapshot")return Z1e("application/json,.json","text",!1)';
        const nextMarker = "const rr=async";
        const start = source.indexOf(startMarker);
        const end = source.indexOf(nextMarker, start);
        assert.ok(start >= 0 && end > start && end - start < 700);
        const body = source.slice(0, start) + source.slice(end);
        const headers = {...response.headers(), "content-length": String(Buffer.byteLength(body))};
        await route.fulfill({ response, headers, body });
      });
      console.log("Diagnostic-only browser probe of the editor picker with the exact shell shortcut removed.");
    }

    if (process.env.SEMIO_TRACE_MESH_PICKER === "1") {
      page.on("console", event => {
        if (event.text().startsWith("mesh-picker-trace")) console.log(event.text());
      });
      const wireProbe = process.env.SEMIO_TRACE_MESH_EFFECT_ASSET !== undefined;
      if (wireProbe) {
        const debuggerSession = await context.newCDPSession(page);
        debuggerSession.on("Debugger.paused", async event => {
          try {
            const frame = event.callFrames.find(value => value.functionName === "Xnt");
            if (frame) {
              const observed = await debuggerSession.send("Debugger.evaluateOnCallFrame", {
                callFrameId: frame.callFrameId,
                expression: "JSON.stringify({readAs: e ?? null, name: l.name})",
                returnByValue: true,
              });
              console.log("mesh-picker-trace actual read mode", observed.result.value);
              const stack = [];
              for (let parent = event.asyncStackTrace; parent && stack.length < 6; parent = parent.parent) {
                stack.push(parent.callFrames.slice(0, 5).map(value => [value.functionName, value.url, value.lineNumber, value.columnNumber]));
              }
              console.log("mesh-picker-trace async callers", JSON.stringify(stack));
            }
          } finally {
            await debuggerSession.send("Debugger.resume");
          }
        });
        await debuggerSession.send("Debugger.enable");
        await debuggerSession.send("Debugger.setAsyncCallStackDepth", { maxDepth: 16 });
      }
      const length = readFileSync(fixture).byteLength;
      await page.addInitScript(({ length, wireProbe }) => {
        const originalDecode = TextDecoder.prototype.decode;
        TextDecoder.prototype.decode = function (input, options) {
          if (input?.byteLength === length) {
            console.log("mesh-picker-trace decoding selected byte extent as text", new Error().stack);
            if (wireProbe) debugger;
          }
          return originalDecode.call(this, input, options);
        };
        const originalBtoa = globalThis.btoa;
        globalThis.btoa = text => {
          if (text.length === length) console.log("mesh-picker-trace base64 for selected byte extent", new Error().stack);
          return originalBtoa(text);
        };
      }, { length, wireProbe });
    }

    try {
      const response = await page.goto(new URL(`/${editor.route}/`, origin).href);
      assert.ok(response?.ok());
      const selector = `[data-surface-id="${editor.world}"]`;
      const world = page.locator(`${selector}:visible`).first();
      await world.locator("canvas").first().waitFor({ timeout: 45_000 });
      await page.locator("html[data-semio-os-ready]").waitFor({state: "attached", timeout: 45_000});
      await page.locator("[data-semio-document-switch]").waitFor({state: "hidden", timeout: 45_000});
      const before = await scene(page, selector);
      await page.evaluate(() => {
        const state = window as unknown as { meshImportObservations: string[] };
        state.meshImportObservations = [];
        const observer = new MutationObserver(() => {
          const notices = document.querySelectorAll('[role="alert"], [role="status"]');
          for (const element of notices) {
            const line = element.textContent?.trim() ?? "";
            if (/file|import|opening|fail|error/i.test(line) && !state.meshImportObservations.includes(line)) state.meshImportObservations.push(line);
          }
        });
        observer.observe(document.body, { childList: true, subtree: true, characterData: true });
      });
      await pick(page, world, fixture);
      await page.waitForFunction(({ selector, oldUrls }) => {
        const raw = document.querySelector(selector)?.getAttribute("data-meshes-json");
        if (!raw) return false;
        return JSON.parse(raw).some((mesh: {url:string}) => mesh.url.startsWith("data:model/gltf-binary;base64,") && !oldUrls.includes(mesh.url));
      }, { selector, oldUrls: before.meshes.map(mesh => mesh.url) }, { timeout: 45_000 });
      const after = await scene(page, selector);
      const added = after.meshes.filter(mesh => !before.meshes.some(old => old.url === mesh.url));
      assert.equal(added.length, 1, "one newly projected mesh");
      const diagnostics = process.env.SEMIO_BROWSER_DIAGNOSTICS;
      if (diagnostics && process.env.SEMIO_CAPTURE_MESH_FORMATS === "1") {
        mkdirSync(diagnostics, { recursive: true });
        writeFileSync(join(diagnostics, `${editor.route}-${format}.glb`), Buffer.from(added[0]!.url.split(",")[1]!, "base64"));
      }
      checkTriangle(added[0]!.url);
      if (format === "glb") {
        assert.deepEqual(Buffer.from(added[0]!.url.split(",")[1]!, "base64"), readFileSync(fixture));
      }
      const projected = after.instances.filter(instance => instance.meshId === added[0]!.id);
      assert.equal(projected.length, 1, "one projected instance uses the imported mesh");
      assert.ok(projected[0]!.id.startsWith("representation-"));
      await page.evaluate(() => {
        const state = window as unknown as { meshImportObservations: string[] };
        state.meshImportObservations = [];
        const observer = new MutationObserver(() => {
          const text = document.body.innerText.split("\n").map(line => line.trim()).filter(line => /file|import|read|invalid|fail|error/i.test(line));
          for (const line of text) if (!state.meshImportObservations.includes(line)) state.meshImportObservations.push(line);
        });
        observer.observe(document.body, { childList: true, subtree: true, characterData: true });
      });
      await pick(page, world, invalid);
      try { await page.waitForFunction(() => (window as unknown as { meshImportObservations: string[] }).meshImportObservations.some(line => line.includes("The file could not be read; the document is unchanged.")), undefined, { timeout: 15_000 }); }
      catch (error) { console.error("invalid-file observations", await page.evaluate(() => (window as unknown as { meshImportObservations: string[] }).meshImportObservations)); throw error; }
      const refused = await scene(page, selector);
      assert.deepEqual(refused.meshes, after.meshes);
      assert.deepEqual(refused.instances, after.instances);
      assert.deepEqual(errors, []);
      console.log(`${editor.route}: picker imported triangle and rejected malformed ${format.toUpperCase()}; scene membership verified`);
    } catch (error) {
      const visibleText = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
      const notices = await page.evaluate(() => (window as unknown as { meshImportObservations?: string[] }).meshImportObservations).catch(() => undefined);
      console.error(JSON.stringify({ editor: editor.route, format, url: page.url(), errors, notices, visibleText: visibleText.trim().slice(0, 2000) }));
      throw error;
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
