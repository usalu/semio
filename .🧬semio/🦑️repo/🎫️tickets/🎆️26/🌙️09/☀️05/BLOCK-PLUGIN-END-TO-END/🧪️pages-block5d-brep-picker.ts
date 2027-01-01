import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { chromium, devices, type Browser, type Page, type Locator } from "playwright";
import { unzipSync, strFromU8 } from "fflate";
import gltfValidator from "gltf-validator";
import { byteFileUrl, parseByteFileUrl, writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { savedDocument, savedDocumentReceipt, verifyOfflineSavedDocument } from "./🧪️browser-saved-document.ts";
import { verifyBrepOffline } from "./🧪️browser-raw-brep-offline.ts";
import { watchRawBrepPreview } from "./🧪️browser-brep-pending.ts";

const paddingOracle = process.argv[2] === "--padding-oracle";
if (!paddingOracle) assert.equal(process.env.SEMIO_BLOCK5D_BREP_PICKER, "1", "Set SEMIO_BLOCK5D_BREP_PICKER=1 for this mounted test");
const origin = new URL(paddingOracle ? "http://127.0.0.1" : process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const fixturePath = "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid";
const fixture = JSON.parse(await readFile(fixturePath + "/🔣️.json", "utf8"));
const pack = await readFile(fixturePath + "/🎒️.pack.semio");
assert.equal(createHash("sha256").update(pack).digest("hex"), fixture.portablePackSha256);
function sourceCarrier(unit: 1 | 2): Buffer {
  const name = Buffer.from("Tetra", "utf8");
  const header = Buffer.alloc(13);
  header.write("SBRP", 0, "ascii");
  header.set([1, unit, 2], 4);
  header.writeUInt16LE(name.length, 7);
  header.writeUInt32LE(pack.length, 9);
  return Buffer.concat([header, name, pack]);
}
const carrier = sourceCarrier(2);
const selector = '[data-surface-id="window:block5d-world"]';

async function command(page: Page, world: Locator, id: string, search: string, keepSelection = false) {
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  const input = dialog.getByRole("combobox");
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const opened = await input.waitFor({ timeout: 3500 }).then(() => true, () => false);
  if (!opened) {
    for (const dismiss of await page.locator("[data-semio-transient-notice]").getByRole("button", { name: "Close", exact: true }).all()) {
      if (await dismiss.isVisible()) await dismiss.click({ timeout: 3000 });
    }
    if (keepSelection) {
      await world.focus();
      await page.keyboard.press("ControlOrMeta+P");
    } else {
      const point = await world.evaluate(surface => {
        const canvas = surface.querySelector("canvas");
        if (!canvas) return null;
        const bounds = canvas.getBoundingClientRect();
        const x = bounds.x + bounds.width / 2;
        const y = bounds.y + bounds.height / 2;
        if (!surface.contains(document.elementFromPoint(x, y))) return null;
        return { x, y };
      });
      assert.ok(point, "The active World is obscured or lacks a canvas");
      await page.mouse.click(point.x, point.y);
      await page.keyboard.press("ControlOrMeta+P");
    }
  }
  await input.fill(search, { timeout: 8000 });
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
}

async function scene(world: Locator) {
  return world.evaluate(node => ({ meshes: JSON.parse(node.getAttribute("data-meshes-json") ?? "[]") as {id:string,url:string}[], instances: JSON.parse(node.getAttribute("data-instances-json") ?? "[]") as {id:string, meshId:string, selected?:boolean}[] }));
}
function attachment(bytes: Buffer): Buffer {
  assert.equal(bytes.toString("ascii", 0, 4), "glTF"); assert.equal(bytes.readUInt32LE(4), 2); assert.equal(bytes.readUInt32LE(8), bytes.length);
  const jsonEnd = 20 + bytes.readUInt32LE(12); const doc = JSON.parse(bytes.toString("utf8", 20, jsonEnd));
  assert.ok(doc.extensionsUsed.includes("SEMIO_brep"));
  assert.equal(doc.accessors[doc.meshes[0].primitives[0].indices].count, 12);
  assert.equal(bytes.toString("ascii", jsonEnd + 4, jsonEnd + 8), "BIN\0");
  const view = doc.bufferViews[doc.extensions.SEMIO_brep.bufferView]; assert.equal(view.buffer, 0);
  const start = jsonEnd + 8 + (view.byteOffset ?? 0); assert.ok(start + view.byteLength <= bytes.length);
  return bytes.subarray(start, start + view.byteLength);
}
function retainedCarrierGlb(glb: Buffer): Buffer {
  const size = 704 * 1024;
  const oldJsonEnd = 20 + glb.readUInt32LE(12);
  const oldBinSize = glb.readUInt32LE(oldJsonEnd);
  assert.ok(oldBinSize < size && oldJsonEnd + 8 + oldBinSize === glb.length);
  const document = JSON.parse(glb.toString("utf8", 20, oldJsonEnd));
  assert.equal(document.buffers.length, 1);
  document.buffers[0].byteLength = size;
  const json = Buffer.from(JSON.stringify(document));
  const jsonSize = (json.length + 3) & ~3;
  const out = Buffer.alloc(20 + jsonSize + 8 + size);
  out.write("glTF"); out.writeUInt32LE(2, 4); out.writeUInt32LE(out.length, 8);
  out.writeUInt32LE(jsonSize, 12); out.write("JSON", 16);
  out.fill(32, 20, 20 + jsonSize); json.copy(out, 20);
  out.writeUInt32LE(size, 20 + jsonSize); out.write("BIN\0", 24 + jsonSize);
  glb.copy(out, 28 + jsonSize, oldJsonEnd + 8);
  assert.deepEqual(attachment(out), attachment(glb));
  return out;
}

async function downloadOriginal(page: Page, world: Locator, expected = carrier, selected?: string) {
  const item = await command(page, world, "exportBrepSource", "Export Semio BRep", selected !== undefined);
  if (selected !== undefined) assert.deepEqual((await scene(world)).instances.filter(row => row.selected).map(row => row.id), [selected]);
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 45_000 }), item.click()]);
  assert.equal(download.suggestedFilename(), "Tetra.sbrep");
  const stream = await download.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  assert.deepEqual(Buffer.concat(chunks), expected, "Block5D must export the exact picked source carrier");
}

async function verifyPreview(glb: Buffer, source: Buffer, name: string) {
  assert.deepEqual(attachment(glb), source);
  const report = await gltfValidator.validateBytes(glb, { uri: name.replace(/\.sbrep$/iu, ".glb") });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const document = JSON.parse(glb.toString("utf8", 20, 20 + glb.readUInt32LE(12)));
  const positions = document.accessors[document.meshes[0].primitives[0].attributes.POSITION];
  const vertices: number[][] = fixture.expected.previewVerticesMetresYUp;
  const scale = source[5] === 1 ? 1000 : 1;
  for (const [field, boundary] of [["min", Math.min], ["max", Math.max]] as const) {
    for (let axis = 0; axis < 3; axis++) {
      const expected = boundary(...vertices.map(point => point[axis] * scale));
      assert.ok(Math.abs(positions[field][axis] - expected) < Math.max(1, Math.abs(expected)) * 1e-6,
        `Expected ${name} preview ${field} on axis ${axis} to be ${expected}`);
    }
  }
}

async function verifyRecoverableOriginalRefusals(page: Page, world: Locator) {
  const cases = [
    { name: "Empty.sbrep", source: Buffer.alloc(0), notice: "“Empty.sbrep” is empty. Choose a file that contains data." },
    { name: "Oversized.sbrep", source: Buffer.alloc(5134), notice: "“Oversized.sbrep” was not imported. The original-file limit for this import is 5,133 bytes. Choose a smaller original file." },
    { name: "Incomplete.sbrep", source: carrier.subarray(0, -1), notice: "“Incomplete.sbrep” could not be imported. Check that the file uses a supported format." },
  ];
  const initial = await scene(world);
  for (const { name, source, notice } of cases) {
    const item = await command(page, world, "openImportBrep", "Import Semio BRep", true);
    const picker = await pickFile(page, item);
    await picker.setFiles({ name, mimeType: "application/octet-stream", buffer: source });
    await page.getByText(notice, { exact: true }).waitFor({ timeout: 30_000 });
    assert.deepEqual(await scene(world), initial, `${name} must not modify the scene`);
  }
}

async function pickOriginal(page: Page, world: Locator, name: string, source: Buffer) {
  const before = await scene(world);
  const finishPending = process.env.SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW === "1" && source === carrier
    ? await watchRawBrepPreview(world, before.instances.map(row => row.id))
    : undefined;
  const item = await command(page, world, "openImportBrep", "Import Semio BRep", true);
  await item.waitFor({ timeout: 15_000 });
  const picker = await pickFile(page, item);
  assert.match(await picker.element().getAttribute("accept") ?? "", /(^|,)\.sbrep(,|$)/);
  await picker.setFiles({ name, mimeType: "application/octet-stream", buffer: source });
  await page.waitForFunction(({ selector, previous }) => {
    const node = document.querySelector(selector);
    if (!node) return false;
    const instances = JSON.parse(node.getAttribute("data-instances-json") ?? "[]") as {id:string,meshId:string}[];
    const meshes = JSON.parse(node.getAttribute("data-meshes-json") ?? "[]") as { id:string, url:string }[];
    return instances.some(row => !previous.includes(row.id) && meshes.some(mesh => mesh.id === row.meshId && mesh.url.startsWith("data:model/gltf-binary;base64,")));
  }, { selector, previous: before.instances.map(row => row.id) }, { timeout: 60_000 });
  await finishPending?.();
  const after = await scene(world);
  const newRows = after.instances.filter(row => !before.instances.some(previous => previous.id === row.id));
  assert.equal(newRows.length, 1, "The original carrier must add one representation");
  const row = newRows[0], mesh = after.meshes.find(mesh => mesh.id === row.meshId);
  assert.ok(mesh);
  const glb = Buffer.from(mesh.url.slice(mesh.url.indexOf(",") + 1), "base64");
  await verifyPreview(glb, source, name);
  return { id: row.id, url: mesh.url, glb };
}

async function selectRepresentation(page: Page, id: string) {
  const panel = page.locator('button[data-slot="panel-tab-button"][id="framework.panel.artifact"]:visible');
  const group = page.locator('[id="panel:framework.panel.artifact/block5d-play-document.representations"]:visible');
  if (!await group.isVisible()) await panel.click({ timeout: 15_000 });
  await group.waitFor({ timeout: 15_000 });
  if (await group.getAttribute("aria-expanded") === "false") await group.click();
  const row = page.locator(`[role="treeitem"][data-ui-node-key=${JSON.stringify("representation:" + id)}]:visible`);
  await row.click({ timeout: 20_000 });
  await row.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 15_000 });
  await page.waitForFunction(({ selector, id }) => {
    const node = document.querySelector(selector);
    const rows = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]") as {id:string,selected?:boolean}[];
    const selected = rows.filter(row => row.selected);
    return selected.length === 1 && selected[0].id === id;
  }, { selector, id }, { timeout: 15_000 });
}

async function verifyAmbiguousSources(page: Page, world: Locator, retainedId: string) {
  const metre = sourceCarrier(1);
  assert.notDeepEqual(metre, carrier);
  const inline = await pickOriginal(page, world, "Tetra metres.sbrep", metre);
  const item = await command(page, world, "exportBrepSource", "Export Semio BRep", true);
  assert.deepEqual((await scene(world)).instances.filter(row => row.selected), [], "Neither original is selected");
  let downloaded = false;
  const unexpected = () => { downloaded = true; };
  page.on("download", unexpected);
  try {
    await item.click();
    await page.getByText("Select one representation with an original Semio BRep source to export.", { exact: true })
      .waitFor({ timeout: 30_000 });
    assert.equal(downloaded, false, "Ambiguous originals must refuse to download");
  } finally { page.off("download", unexpected); }
  await selectRepresentation(page, inline.id);
  await downloadOriginal(page, world, metre, inline.id);
  await selectRepresentation(page, retainedId);
  await downloadOriginal(page, world, carrier, retainedId);
}

async function verifyRetainedSource(browser: Awaited<ReturnType<typeof chromium.launch>>, glb: Buffer) {
  const input = retainedCarrierGlb(glb);
  assert.equal((await gltfValidator.validateBytes(input, { uri: "retained-tetra.glb" })).issues.numErrors, 0);
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage(), errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/block5d/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const tab = page.getByRole("tab", { name: "World", exact: true }); if (await tab.isVisible()) await tab.click();
    const world = page.locator(`${selector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    const before = await scene(world);
    const item = await command(page, world, "openImportMesh", "Import Mesh");
    const chooser = await pickFile(page, item);
    await chooser.setFiles({ name: "retained-tetra.glb", mimeType: "model/gltf-binary", buffer: input });
    const result = await page.waitForFunction(({ selector, old }) => {
      const meshes = JSON.parse(document.querySelector(selector)?.getAttribute("data-meshes-json") ?? "[]") as { url: string }[];
      return meshes.find(mesh => mesh.url.startsWith("semio-blob:") && !old.includes(mesh.url))?.url;
    }, { selector, old: before.meshes.map(mesh => mesh.url) }, { timeout: 60_000 });
    const url = await result.jsonValue();
    assert.ok(url);
    const reference = parseByteFileUrl(url);
    assert.ok(reference);
    assert.equal(reference.byteSize, input.length);
    const id = await savedDocument(page, [reference.root]);
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    if (await tab.isVisible()) await tab.click();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    await page.waitForFunction(({ selector, url }) => {
      const meshes = JSON.parse(document.querySelector(selector)?.getAttribute("data-meshes-json") ?? "[]") as { url: string }[];
      return meshes.some(mesh => mesh.url === url);
    }, { selector, url }, { timeout: 45_000 });
    assert.equal(await savedDocument(page, [reference.root]), id);
    await downloadOriginal(page, world);
    const retained = await scene(world);
    const mesh = retained.meshes.find(row => row.url === url);
    const instance = retained.instances.find(row => row.meshId === mesh?.id);
    assert.ok(instance, "The durable mesh must have a World instance");
    await verifyAmbiguousSources(page, world, instance.id);
    assert.deepEqual(errors, []);
    console.log("Block5D saved and reloaded the retained GLB and downloaded both selected originals byte for byte");
  } finally { await context.close(); }
}

async function verifyTouchOriginalPicker(browser: Browser) {
  const context = await browser.newContext({ ...devices["Pixel 7"], viewport: { width: 390, height: 844 }, locale: "en-US" });
  try {
    const page = await context.newPage(), errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/block5d/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    await page.locator('[data-slot="mode"][data-mobile="true"]').first().waitFor({ timeout: 15_000 });
    await page.getByRole("tab", { name: "Plan", exact: true }).tap();
    const point = await page.waitForFunction(() => {
      const plan = document.querySelector('[data-surface-id="window:block5d-board"][data-drawing-surface]');
      if (!plan) return null;
      const rect = plan.getBoundingClientRect();
      for (const [px, py] of [[0.20, 0.45], [0.65, 0.42]]) {
        const x = Math.round(rect.left + rect.width * px), y = Math.round(rect.top + rect.height * py);
        const target = document.elementFromPoint(x, y);
        if (target?.closest("[data-drawing-surface]") === plan && !target.closest("[data-surface-control], [data-shell-fault-boundary], [data-canvas-outline]")) return { x, y };
      }
      return null;
    }, null, { timeout: 20_000 });
    const location = await point.jsonValue();
    assert.ok(location, "The Plan must expose a touchable drawing point");
    const touch = await context.newCDPSession(page);
    try {
      await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [location] });
      try { await page.getByRole("menu").first().waitFor({ timeout: 10_000 }); }
      finally { await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] }); }
    } finally { await touch.detach(); }
    const group = page.getByRole("menuitem", { name: /^\d*\s*Import$/u });
    await group.tap({ timeout: 15_000 });
    const item = page.getByRole("menuitem", { name: /Import Semio BRep/u });
    const picker = await pickFile(page, item, true);
    assert.match(await picker.element().getAttribute("accept") ?? "", /(^|,)\.sbrep(,|$)/);
    await picker.setFiles({ name: "Tetra.sbrep", mimeType: "application/octet-stream", buffer: carrier });
    const tab = page.getByRole("tab", { name: "World", exact: true });
    await tab.tap();
    await tab.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 20_000 });
    const url = await page.waitForFunction(selector => {
      const surface = document.querySelector(selector);
      const meshes = JSON.parse(surface?.getAttribute("data-meshes-json") ?? "[]") as {id:string,url:string}[];
      const instances = JSON.parse(surface?.getAttribute("data-instances-json") ?? "[]") as {meshId:string}[];
      for (const mesh of meshes) {
        if (!mesh.url.startsWith("data:model/gltf-binary;base64,") || !instances.some(instance => instance.meshId === mesh.id)) continue;
        const decoded = Uint8Array.from(atob(mesh.url.slice(mesh.url.indexOf(",") + 1)), char => char.charCodeAt(0));
        if (decoded.length < 20) continue;
        const end = 20 + new DataView(decoded.buffer).getUint32(12, true);
        if (end > decoded.length) continue;
        try {
          const document = JSON.parse(new TextDecoder().decode(decoded.subarray(20, end)));
          if (document.extensions?.SEMIO_brep) return mesh.url;
        } catch { continue; }
      }
      return null;
    }, selector, { timeout: 60_000 });
    const source = await url.jsonValue();
    assert.ok(source);
    await verifyPreview(Buffer.from(source.slice(source.indexOf(",") + 1), "base64"), carrier, "Tetra.sbrep");
    assert.deepEqual(errors, []);
    console.log("The phone-size Plan touch menu imported the exact BRep and its linked World showed the verified preview");
  } finally { await context.close(); }
}

function values(value: unknown): string[] {
  if (typeof value === "string") return [value];
  if (Array.isArray(value)) return value.flatMap(values);
  return value && typeof value === "object" ? Object.values(value).flatMap(values) : [];
}

async function pickFile(page: Page, item: Locator, touch = false) {
  const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
  void chooser.catch(() => undefined);
  const retry = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true })
    .waitFor({ state: "visible", timeout: 8_000 }).then(() => true, () => false);
  const activate = (control: Locator) => touch ? control.tap() : control.click();
  await activate(item);
  const first = await Promise.race([chooser.then(value => ({ value })), retry.then(visible => ({ visible }))]);
  if ("value" in first) return first.value;
  if (first.visible) await activate(page.getByRole("button", { name: "Try again", exact: true }));
  return chooser;
}

async function verifyPuzzleHandoff(page: Page, destination: URL, file: { name: string; mimeType: string; buffer: Buffer }, kindId: string, label: string, expectedUrl: string, expectedGlb: Buffer) {
  assert.notEqual(destination.origin, origin.origin, "The Puzzle adopter must use separate origin storage");
  destination.searchParams.set("plugin", "puzzle5d");
  assert.ok((await page.goto(destination.href))?.ok());
  const ready = async () => {
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  };
  await ready();
  const worldSelector = '[data-slot="window"][id="puzzle5d-3d"] [data-instances-json]';
  const boardSelector = '[data-slot="window"][id="puzzle5d-2d"] [data-board-positions-json]';
  const world = page.locator(worldSelector).first(), board = page.locator(boardSelector).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await board.waitFor({ timeout: 45_000 });
  const boardPositions = async () => JSON.parse((await board.getAttribute("data-board-positions-json")) ?? "{}");
  const baseline = await boardPositions();
  const initial = await savedDocumentReceipt(page, []);
  const reference = await writeByteFile(expectedGlb.length, async (from, to) => expectedGlb.subarray(from, to), async () => {});
  const retainedUrl = byteFileUrl(reference);
  assert.ok(retainedUrl);
  const roots = file.mimeType === "application/zip" ? [reference.root] : [];
  const item = await command(page, world, "openImportSnapshot", "Import");
  await (await pickFile(page, item)).setFiles(file);
  const panel = page.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first();
  if (await panel.isVisible()) await panel.click();
  const keyHandle = await page.waitForFunction((id) => {
    const prefix = "puzzle5d-play-kinds.parts.";
    const keys = [...document.querySelectorAll('[role="treeitem"][data-ui-node-key]')].filter(node => node.getClientRects().length > 0).map(node => node.getAttribute("data-ui-node-key") ?? "").filter(key => {
      if (!key.startsWith(prefix)) return false;
      const tail = key.slice(prefix.length), separator = tail.indexOf(".");
      return separator > 0 && /^[0-9]+$/.test(tail.slice(0, separator)) && tail.slice(separator + 1) === id;
    });
    return keys.length === 1 ? keys[0] : false;
  }, kindId, { timeout: 30_000 });
  const key = await keyHandle.jsonValue(); assert.equal(typeof key, "string");
  const row = page.locator(`[role="treeitem"][data-ui-node-key=${JSON.stringify(key)}]:visible`);
  assert.equal(await row.count(), 1, "Imported kind ID must identify exactly one visible catalogue row");
  assert.ok((await row.innerText()).includes(label), "Imported kind must show its exported label");
  assert.deepEqual(await boardPositions(), baseline, "Import must leave the existing board intact");
  const imported = await savedDocumentReceipt(page, roots, initial);
  const placement = async (id?: string) => {
    const handle = await page.waitForFunction(async ({ id, existing, boardSelector, worldSelector, expectedUrl, retainedUrl, glb }) => {
      const world = document.querySelector(worldSelector), board = document.querySelector(boardSelector);
      const positions = JSON.parse(board?.getAttribute("data-board-positions-json") ?? "{}");
      const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as {
        id: string; meshId: string; scale: number[]; rotation: number[]; provisional?: boolean;
      }[];
      const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url?: string }[];
      for (const part of instances) {
        if ((id ? part.id !== id : existing.includes(part.id)) || !(part.id in positions) || part.provisional) continue;
        const url = meshes.find(mesh => mesh.id === part.meshId)?.url;
        let matches = url === expectedUrl || url === retainedUrl;
        if (!matches && url?.startsWith("blob:")) {
          try {
            const response = await fetch(url);
            const bytes = new Uint8Array(await response.arrayBuffer());
            matches = response.ok && bytes.length === glb.length && bytes.every((byte, index) => byte === glb[index]);
          } catch { matches = false; }
        }
        if (matches) return { id: part.id, position: positions[part.id], rotation: part.rotation, scale: part.scale };
      }
      return false;
    }, { id, existing: Object.keys(baseline), boardSelector, worldSelector, expectedUrl, retainedUrl, glb: [...expectedGlb] }, { timeout: 30_000 });
    try {
      const result = await handle.jsonValue();
      assert.ok(result);
      assert.deepEqual(await boardPositions(), { ...baseline, [result.id]: result.position });
      return result;
    } finally { await handle.dispose(); }
  };
  const rendered = async () => {
    const failure = world.locator('[data-slot="world-mesh-failed"]');
    await failure.waitFor({ state: "attached", timeout: 20_000 });
    await world.getByRole("progressbar", { name: "Loading meshes" }).waitFor({ state: "hidden", timeout: 30_000 });
    assert.equal(await failure.getAttribute("data-failed-meshes"), "0");
  };
  await row.click();
  const part = await placement();
  await rendered();
  const placed = await savedDocumentReceipt(page, roots, imported);
  await world.focus();
  await page.keyboard.press("ControlOrMeta+Z");
  await page.waitForFunction(({ id, boardSelector, worldSelector }) => {
    const board = document.querySelector(boardSelector), world = document.querySelector(worldSelector);
    if (!board || !world) return false;
    return !(id in JSON.parse(board.getAttribute("data-board-positions-json") ?? "{}")) &&
      !JSON.parse(world.getAttribute("data-instances-json") ?? "[]").some((part: { id: string }) => part.id === id);
  }, { id: part.id, boardSelector, worldSelector }, { timeout: 30_000 });
  assert.deepEqual(await boardPositions(), baseline);
  const undone = await savedDocumentReceipt(page, roots, placed);
  await world.focus();
  await page.keyboard.press("ControlOrMeta+Shift+Z");
  assert.deepEqual(await placement(part.id), part);
  const saved = await savedDocumentReceipt(page, roots, undone);

  const library = async () => {
    await (await command(page, world, "documents.show", "Documents")).click({ timeout: 15_000 });
    const panel = page.locator("[data-semio-document-library]");
    await panel.waitFor({ timeout: 30_000 });
    return panel;
  };
  await verifyOfflineSavedDocument(page, library, ready, saved, roots, async () => {
    assert.deepEqual(await placement(part.id), part);
    await rendered();
  });
  console.log("Puzzle5D placed, undid, redid and reopened the same raw BRep catalog mesh offline");
}

if (paddingOracle) {
  const input = await readFile(process.argv[3]!);
  const authored = attachment(input);
  assert.equal(authored[5], 2);
  assert.deepEqual(authored.subarray(13 + authored.readUInt16LE(7)), pack);
  await verifyPreview(input, authored, "Tetra.sbrep");
  const expanded = retainedCarrierGlb(input);
  assert.ok(expanded.length > 512 * 1024);
  const report = await gltfValidator.validateBytes(expanded, { uri: "retained-tetra.glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  assert.deepEqual(attachment(expanded), attachment(input));
  console.log(`The padded GLB is valid, keeps the exact source carrier, and measures ${expanded.length} bytes.`);
  process.exit(0);
}

const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage(); const errors: string[] = []; page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/block5d/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const tab = page.getByRole("tab", { name: "World", exact: true }); if (await tab.isVisible()) await tab.click();
    const world = page.locator(`${selector}:visible`).first(); await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    if (process.env.SEMIO_BLOCK5D_BREP_ERRORS === "1") await verifyRecoverableOriginalRefusals(page, world);
    const { url, glb } = await pickOriginal(page, world, "Tetra.sbrep", carrier);
    await downloadOriginal(page, world);
    const exportItem = await command(page, world, "exportPuzzleCatalog", "Export Puzzle Catalog"); const pending = page.waitForEvent("download", { timeout: 30_000 }); await exportItem.click();
    const download = await pending; const stream = await download.createReadStream(); assert.ok(stream); const chunks: Buffer[] = []; for await (const chunk of stream) chunks.push(Buffer.from(chunk));
    const bytes = Buffer.concat(chunks); let catalog: unknown; let archive: Record<string, Uint8Array> | undefined;
    if (bytes.subarray(0, 2).toString() === "PK") { archive = unzipSync(bytes); assert.ok(archive["catalog.json"]); catalog = JSON.parse(strFromU8(archive["catalog.json"])); } else catalog = JSON.parse(bytes.toString("utf8"));
    const strings = values(catalog); if (!strings.includes(url)) { assert.ok(archive, "Catalog omits the attached GLB"); assert.ok(strings.some(value => value.startsWith("semio-catalog:") && archive![value.slice("semio-catalog:".length)] && Buffer.from(archive![value.slice("semio-catalog:".length)]).equals(glb)), "Catalog does not reference the exact GLB bytes"); }
    assert.deepEqual(errors, []);
    const consumerText = process.env.SEMIO_PUZZLE_CATALOG_CONSUMER;
    if (consumerText) {
      const consumer = new URL(consumerText); assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(consumer.hostname));
      const partKind = (catalog as {partKind?: {id?: unknown; label?: unknown}}).partKind;
      const kindId = partKind?.id, label = partKind?.label;
      assert.ok(typeof kindId === "string" && kindId.length > 0, "Exported catalog lacks a part kind ID");
      assert.ok(typeof label === "string" && label.length > 0, "Exported catalog lacks a part label");
      const puzzle = await context.newPage(); const puzzleErrors: string[] = []; puzzle.on("pageerror", error => puzzleErrors.push(error.message));
      await verifyPuzzleHandoff(puzzle, consumer, { name: download.suggestedFilename(), mimeType: archive ? "application/zip" : "application/json", buffer: bytes }, kindId, label, url, glb);
      assert.deepEqual(puzzleErrors, []);
    }
    if (process.env.SEMIO_BLOCK5D_BREP_RETAINED_EXPORT === "1") await verifyRetainedSource(browser, glb);
    console.log("Block5D original picker, exact BRep download, SEMIO_brep attachment and catalog handoff passed");
  } finally { await context.close(); }
  if (process.env.SEMIO_BREP_RAW_OFFLINE === "1") await verifyBrepOffline(browser, selector, async page => {
    assert.ok((await page.goto(new URL("/block5d/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const tab = page.getByRole("tab", { name: "World", exact: true });
    if (await tab.isVisible()) await tab.click();
    const world = page.locator(`${selector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    return world;
  }, async (page, world) => {
    await world.focus();
    await page.keyboard.press("ControlOrMeta+P");
    const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
    await palette.getByRole("combobox").fill("Documents");
    await palette.locator('[data-command-item-id="documents.show"]').click({ timeout: 15_000 });
    const library = page.locator("[data-semio-document-library]");
    await library.waitFor({ timeout: 30_000 });
    return library;
  }, async (page, world) => {
    const { id, url } = await pickOriginal(page, world, "Tetra.sbrep", carrier);
    return { id, url };
  }, (page, world) => downloadOriginal(page, world), async page => {
    const tab = page.getByRole("tab", { name: "World", exact: true });
    if (await tab.isVisible()) await tab.click();
  });
  if (process.env.SEMIO_BLOCK5D_BREP_MOBILE === "1") await verifyTouchOriginalPicker(browser);
} finally { await browser.close(); }
