import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import type { Browser, Locator, Page } from "playwright";
import validator from "gltf-validator";
import { Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";

const fixtures = [
  { name: "Window", sha256: "2c7519b2976d0cb13fe180b9baaaaf2cb8fe5d211d2b78cb1f17c80ea129bd95" },
  { name: "Sphere", sha256: "e91c2adf02c28039e4c88d96dd023e0c9eb48f285db45db7fd85d4bbc745579a" },
] as const;
type Variant = "block3d" | "block5d";
type Position = [number, number, number];

type Scene = { meshes: { id: string; url: string }[]; instances: { id: string; meshId: string; position: Position; provisional?: boolean }[] };
function sbrepId(bytes: Buffer): string {
  assert.ok(bytes.length >= 13);
  assert.equal(bytes.subarray(0, 4).toString("ascii"), "SBRP");
  assert.equal(bytes[4], 1);
  const idLength = bytes.readUInt16LE(7), packLength = bytes.readUInt32LE(9);
  assert.equal(13 + idLength + packLength, bytes.length);
  return new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(13, 13 + idLength));
}
function glb(bytes: Buffer) {
  assert.equal(bytes.subarray(0, 4).toString("ascii"), "glTF");
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  const jsonEnd = 20 + bytes.readUInt32LE(12);
  assert.equal(bytes.subarray(16, 20).toString("ascii"), "JSON");
  assert.equal(bytes.subarray(jsonEnd + 4, jsonEnd + 8).toString("ascii"), "BIN\0");
  assert.equal(jsonEnd + 8 + bytes.readUInt32LE(jsonEnd), bytes.length);
  return { document: JSON.parse(bytes.toString("utf8", 20, jsonEnd)), binary: jsonEnd + 8 };
}
function bufferView(bytes: Buffer, document: any, binary: number, index: number): Buffer {
  const view = document.bufferViews[index];
  assert.ok(view && view.buffer === 0 && Number.isSafeInteger(view.byteLength) && view.byteLength >= 0);
  const offset = view.byteOffset ?? 0;
  assert.ok(Number.isSafeInteger(offset) && offset >= 0 && binary + offset + view.byteLength <= bytes.length);
  return bytes.subarray(binary + offset, binary + offset + view.byteLength);
}
async function scene(world: Locator): Promise<Scene> {
  return world.evaluate(node => ({
    meshes: JSON.parse(node.getAttribute("data-meshes-json") ?? "[]"),
    instances: JSON.parse(node.getAttribute("data-instances-json") ?? "[]"),
  }));
}
async function command(page: Page, world: Locator, id: string, search: string): Promise<Locator> {
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  const input = dialog.getByRole("combobox");
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  if (!await input.waitFor({ timeout: 3500 }).then(() => true, () => false)) {
    for (const dismiss of await page.locator("[data-semio-transient-notice]").getByRole("button", { name: "Close", exact: true }).all()) {
      if (await dismiss.isVisible()) await dismiss.click({ timeout: 3000 });
    }
    await world.focus();
    await page.keyboard.press("ControlOrMeta+P");
  }
  await input.fill(search, { timeout: 8000 });
  const item = dialog.locator(`[data-command-item-id="${id}"], [data-command-item-id$=".${id}"]`).first();
  await item.waitFor({ timeout: 15_000 });
  return item;
}
async function pickFile(page: Page, item: Locator, name: string, bytes: Buffer): Promise<void> {
  const chooser = page.waitForEvent("filechooser", { timeout: 25_000 });
  void chooser.catch(() => undefined);
  const retry = page.getByRole("button", { name: "Try again", exact: true });
  const blocked = retry.waitFor({ timeout: 8000 }).then(() => true, () => false);
  await item.click();
  if (await Promise.race([chooser.then(() => false), blocked])) await retry.click();
  const file = await chooser;
  assert.match(await file.element().getAttribute("accept") ?? "", /(^|,)\.sbrep(,|$)/);
  await file.setFiles({ name: `${name}.sbrep`, mimeType: "application/octet-stream", buffer: bytes });
}
async function pickOriginal(page: Page, world: Locator, selector: string, name: string, original: Buffer): Promise<string> {
  const before = await scene(world);
  await pickFile(page, await command(page, world, "openImportBrep", "Import Semio BRep"), name, original);
  await page.waitForFunction(({ selector, previous }) => {
    const node = document.querySelector(selector);
    const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; provisional?: boolean }[];
    const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
    return instances.some(row => !previous.includes(row.id) && !row.provisional && meshes.some(mesh => mesh.id === row.meshId && mesh.url.startsWith("data:model/gltf-binary;base64,")));
  }, { selector, previous: before.instances.map(row => row.id) }, { timeout: 60_000 });
  const after = await scene(world);
  const added = after.instances.filter(row => !before.instances.some(previous => previous.id === row.id) && !row.provisional);
  assert.equal(added.length, 1, `${name} must add exactly one representation`);
  const mesh = after.meshes.find(row => row.id === added[0]!.meshId);
  assert.ok(mesh);
  assert.ok(mesh.url.startsWith("data:model/gltf-binary;base64,"));
  const preview = Buffer.from(mesh.url.slice(mesh.url.indexOf(",") + 1), "base64");
  const parsed = glb(preview);
  assert.ok(parsed.document.extensionsUsed.includes("SEMIO_brep"));
  assert.deepEqual(bufferView(preview, parsed.document, parsed.binary, parsed.document.extensions.SEMIO_brep.bufferView), original);
  const report = await validator.validateBytes(new Uint8Array(preview));
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  return added[0]!.id;
}
export async function verifyBrepAssembly(bytes: Buffer, sources: { name: string; bytes: Buffer; position: Position }[]): Promise<void> {
  const report = await validator.validateBytes(new Uint8Array(bytes));
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const { document, binary } = glb(bytes);
  assert.ok(document.extensionsUsed.includes("SEMIO_brep_assembly"));
  const parts = document.extensions.SEMIO_brep_assembly.parts as { node: number; sourceBufferView: number }[];
  assert.equal(parts.length, sources.length);
  assert.equal(new Set(parts.map(part => part.node)).size, sources.length);
  const seen = new Set<string>();
  const parsed = await new GLTFLoader().parseAsync(new Uint8Array(bytes).buffer, "");
  parsed.scene.updateMatrixWorld(true);
  for (const part of parts) {
    const original = bufferView(bytes, document, binary, part.sourceBufferView);
    const source = sources.find(entry => entry.bytes.equals(original));
    assert.ok(source, "Every assembly source must equal one of the picked originals");
    assert.ok(!seen.has(source.name), "Each original must occur exactly once");
    seen.add(source.name);
    const node = parsed.scene.children.find(object => parsed.parser.associations.get(object as never)?.nodes === part.node);
    assert.ok(node, "Each source must refer to a distinct exported scene node");
    const [x, y, z] = source.position;
    assert.ok(node.getWorldPosition(new Vector3()).distanceTo(new Vector3(x, z, -y)) < 1e-10, "The GLB node must match its Block world placement");
    let meshes = 0;
    node.traverse(object => { if ((object as { isMesh?: boolean }).isMesh) meshes++; });
    assert.ok(meshes > 0, `${source.name} must retain rendered geometry`);
  }
  assert.equal(seen.size, sources.length);
}

async function arrangeBlock3d(page: Page, selector: string): Promise<void> {
  const arrangement = page.locator('[id="block3d-world/block3d-arrangement"]:visible');
  const unfold = page.locator('[id="framework.window.block3d-world.measures.unfold"]:visible');
  await arrangement.or(unfold).first().waitFor({ timeout: 15_000 });
  if (await unfold.isVisible()) await unfold.click();
  await arrangement.click({ timeout: 15_000 });
  await page.getByRole("option", { name: "Y", exact: true }).click({ timeout: 15_000 });
  await page.waitForFunction(selector => {
    const arrangement = document.getElementById("block3d-world/block3d-arrangement");
    if (arrangement?.getAttribute("data-published-value") !== "y") return false;
    const world = document.querySelector(selector);
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as { position: Position }[];
    return instances.length === 2 && instances.every(({ position }) => position[0] === 0 && position[2] === 0) &&
      instances.some(({ position }) => position[1] === 0) && instances.some(({ position }) => position[1] > 0);
  }, selector, { timeout: 30_000 });
  await page.locator('[id="framework.window.block3d-world.measures.fold"]:visible').click({ timeout: 15_000 });
}

export async function mountedBlockBrepGlb(browser: Browser, origin: URL, variant: Variant): Promise<{ name: string; bytes: Buffer }> {
  const selector = '[data-surface-id="window:' + variant + '-world"]';
  assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
  const sources = await Promise.all(fixtures.map(async fixture => {
    const bytes = await readFile(new URL(`./🗑️generated/pinned-${fixture.name}.sbrep`, import.meta.url));
    assert.equal(createHash("sha256").update(bytes).digest("hex"), fixture.sha256);
    assert.equal(sbrepId(bytes), fixture.name);
    return { name: fixture.name, bytes };
  }));
  assert.equal(new Set(sources.map(source => sbrepId(source.bytes))).size, sources.length);
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage(), errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/" + variant + "/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const tab = page.getByRole("tab", { name: "World", exact: true });
    if (await tab.isVisible()) await tab.click();
    const world = page.locator(`${selector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    if ((await scene(world)).instances.length) {
      await (await command(page, world, "documents.show", "Documents")).click();
      const library = page.locator("[data-semio-document-library]");
      await library.waitFor({ timeout: 30_000 });
      await library.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
      await library.waitFor({ state: "hidden", timeout: 30_000 });
      await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
      await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    }
    assert.equal((await scene(world)).instances.length, 0, "The isolated document must start empty");
    const authored = [];
    for (const source of sources) {
      authored.push({ ...source, id: await pickOriginal(page, world, selector, source.name, source.bytes) });
    }
    assert.equal((await scene(world)).instances.filter(row => !row.provisional).length, sources.length);
    if (variant === "block3d") await arrangeBlock3d(page, selector);
    const settled = await scene(world);
    const parts = authored.map(source => {
      const row = settled.instances.find(instance => instance.id === source.id);
      assert.ok(row);
      const position: Position = variant === "block3d" ? row.position : [0, 0, 0];
      return { ...source, position };
    });
    await (await command(page, world, "exportSnapshot", "Export")).click({ timeout: 15_000 });
    const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).last();
    await execute.waitFor({ timeout: 15_000 });
    const select = page.locator("select:visible").filter({ has: page.locator('option[value="glb"]') });
    if (await select.count()) await select.last().selectOption("glb");
    else {
      await page.getByRole("combobox", { name: "Format", exact: true }).filter({ visible: true }).last().click();
      await page.getByRole("option", { name: "GLB — the shown representations as a 3D model", exact: true }).click();
    }
    const pending = page.waitForEvent("download", { timeout: 45_000 });
    await execute.click();
    const download = await pending, name = download.suggestedFilename();
    assert.match(name, /\.glb$/iu);
    const stream = await download.createReadStream();
    assert.ok(stream);
    const chunks: Buffer[] = [];
    for await (const chunk of stream) chunks.push(Buffer.from(chunk));
    const bytes = Buffer.concat(chunks);
    await verifyBrepAssembly(bytes, parts);
    assert.deepEqual(errors, []);
    return { name, bytes };
  } finally { await context.close(); }
}
