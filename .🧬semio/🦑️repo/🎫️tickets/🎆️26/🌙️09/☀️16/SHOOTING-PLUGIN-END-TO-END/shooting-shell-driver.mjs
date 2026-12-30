/** 🕹️ Drives the Shooting shell in one attached page through either renderer: chrome, commands, panels, inspector and document. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { byteFileUrl, writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

const manifest = await readFile(join(findWorkspaceRoot(), "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs"), "utf8");
const saveLabel = manifest.match(/\.shell_command\("saveDownload", LocalizedLabel::native\("([^"]*)"/)[1];

export const mod = process.platform === "darwin" ? "Meta" : "Control";
export const escape = text => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

export let page, wgpu, output, mirror, root, crashed = false;

/** 🔌️ Makes `next` the page every helper drives and records its downloads under `folder`. */
export const attach = (next, { renderer = "react", folder }) => {
  page = next;
  wgpu = renderer === "wgpu";
  output = folder;
  crashed = false;
  mirror = next.locator("#semio-wgpu-accessibility");
  root = wgpu ? mirror : next.locator("body");
  next.on("crash", () => { if (next === page) crashed = true; });
};

export const waitUntil = async (label, check, timeout = 90_000, interval = 300) => {
  const deadline = Date.now() + timeout;
  for (;;) {
    assert.ok(!crashed, `the page crashed while waiting for ${label}`);
    const fault = await page.locator("html").getAttribute("data-semio-os-error");
    assert.equal(fault, null, `${label}: the renderer reported ${fault}`);
    const result = await check();
    if (result) return result;
    if (Date.now() >= deadline) throw new Error(`timed out waiting for ${label}`);
    await page.waitForTimeout(interval);
  }
};
export const clickChrome = async id => {
  const hit = await waitUntil(`chrome control ${id}`, () => page.evaluate(async id => {
    const bridge = window.semioWgpuIntrospection;
    return bridge ? JSON.parse(await bridge.dumpChrome()).hits.find(target => target.controlId === id)?.rect : null;
  }, id));
  const [x, y, width, height] = hit;
  await page.mouse.click(x + width / 2, y + height / 2);
};
export const named = (role, name) => root.getByRole(role, { name, exact: typeof name === "string", includeHidden: wgpu }).first();
export const activate = async control => {
  await control.waitFor({ state: "attached", timeout: 60_000 });
  if (wgpu) await control.dispatchEvent("click");
  else await control.click();
};
export const focusShell = async () => {
  if (wgpu) await page.locator("canvas").first().focus();
  else await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
};
export const press = async keys => {
  await focusShell();
  await page.keyboard.press(keys);
  await page.waitForTimeout(700);
};
export const invoke = async (label, { trusted = false } = {}) => {
  const button = named("button", label);
  if (await button.count() && !(wgpu && trusted)) return activate(button);
  const input = wgpu ? mirror.locator('input[data-node-key="ui.search.input"]') : page.locator("[role='dialog'] [data-slot='command-input']").first();
  for (let attempt = 0; attempt < 30 && (!await input.count() || !wgpu && !await input.isVisible()); attempt++) await press(`${mod}+p`);
  await input.fill(label, { force: wgpu, timeout: 30_000 });
  const result = wgpu ? named("option", label) : page.getByText(label, { exact: true }).last();
  if (wgpu && trusted) await clickChrome(await result.getAttribute("data-node-key", { timeout: 60_000 }));
  else await activate(result);
  if (wgpu) await input.waitFor({ state: "detached", timeout: 90_000 });
};
export const snapshot = async () => {
  const pending = page.waitForEvent("download", { predicate: item => item.suggestedFilename() === "shooting.snapshot.json", timeout: 60_000 });
  pending.catch(() => {});
  await invoke(saveLabel);
  const path = join(output, "document.ops.json");
  await (await pending).saveAs(path);
  return JSON.parse(await readFile(path, "utf8"));
};
export const waitDocument = async (label, predicate, timeout = 60_000) => {
  let last;
  try {
    return await waitUntil(label, async () => { last = await snapshot(); return predicate(last) ? last : null; }, timeout, 800);
  } catch (error) {
    error.document = last;
    throw error;
  }
};
export const panel = async (id, probe) => {
  for (let attempt = 0; attempt < 2; attempt++) {
    if (await probe.count()) return;
    if (wgpu) await clickChrome(id);
    else await page.locator(`[id="${id}"]`).first().click();
    if (await probe.first().waitFor({ state: "attached", timeout: 20_000 }).then(() => true, () => false)) return;
  }
  throw new Error(`panel ${id} does not open`);
};
export const openInspector = () => panel("framework.panel.inspection", root.getByRole("combobox", { name: "Projection", exact: true, includeHidden: wgpu }));
export const openCatalogue = () => panel("framework.panel.catalogue", root.getByRole("treeitem", { name: /^SVG Rectangle/, includeHidden: wgpu }));
export const openArtifact = () => panel("framework.panel.artifact", root.getByRole("treeitem", { name: /^Duplicate/, includeHidden: wgpu }));
export const locate = async (locator, label) => {
  if (await locator.count()) return locator;
  if (await locator.waitFor({ state: "attached", timeout: 4_000 }).then(() => true, () => false)) return locator;
  await page.mouse.move(1450, 500);
  await page.mouse.wheel(0, -40_000);
  for (let step = 0; step < 40; step++) {
    await page.waitForTimeout(300);
    if (await locator.count()) return locator;
    await page.mouse.wheel(0, 350);
  }
  throw new Error(`the inspector has no control "${label}"`);
};
export const inspect = async (label, locator) => {
  await openInspector();
  const found = await locate(locator, label);
  if (!wgpu) await found.scrollIntoViewIfNeeded();
  return found;
};
export const field = label => inspect(String(label), wgpu
  ? mirror.getByRole("textbox", { name: label, exact: typeof label === "string", includeHidden: true }).or(mirror.getByRole("spinbutton", { name: label, exact: typeof label === "string", includeHidden: true })).first()
  : page.getByLabel(label, { exact: typeof label === "string" }).and(page.locator("input")).first());
export const type = async (label, value) => {
  const input = await field(label);
  await input.fill(String(value), { force: wgpu });
  if (wgpu) await input.blur();
  else await input.press("Tab");
};
export const choose = async (label, option) => {
  await activate(await inspect(label, named("combobox", label)));
  await activate(named("option", option));
};
export const toggle = async label => activate(await inspect(label, root.getByRole("checkbox", { name: label, exact: true, includeHidden: wgpu }).or(root.getByRole("switch", { name: label, exact: true, includeHidden: wgpu })).first()));
export const button = async label => activate(await inspect(label, named("button", label)));
export const treeRows = (label, expandable) => {
  const rows = root.locator(`[role="treeitem"]${expandable ? "[aria-expanded]" : ":not([aria-expanded])"}`), name = new RegExp(`^\\s*${escape(label)}`);
  return wgpu ? rows.and(mirror.getByRole("treeitem", { name, includeHidden: true })) : rows.filter({ hasText: name });
};
export const setOpen = async (label, open) => {
  const row = await inspect(label, treeRows(label, true).last());
  if (await row.getAttribute("aria-expanded") === String(open)) return row;
  if (wgpu) await row.dispatchEvent("click");
  else await row.click({ position: { x: 24, y: 8 } });
  await waitUntil(`"${label}" to ${open ? "open" : "close"}`, async () => await row.getAttribute("aria-expanded") === String(open), 30_000);
  return row;
};

/** 🏷️ The panel row of one tree key, whatever its name, marker or actions read. */
export const keyedRow = key => root.locator(`[role="treeitem"][data-ui-node-key="${key}"]`).first();
export const shotRow = id => keyedRow(`shooting-shot:${id}`);
export const assetRow = id => keyedRow(id);
/** 🌍️ The 3D view's host, which publishes what it draws, what is picked and where its camera and transform handles are. */
export const scene = () => page.locator("[data-surface-id][data-instances-json]").first();
export const sceneData = async name => JSON.parse(await scene().getAttribute(`data-${name}`) ?? "null");

export const assetBytes = asset => Buffer.from(asset?.url.match(/^data:[^,]*;base64,(.*)$/s)?.[1] ?? "", "base64");
/** 🔖️ The `semio-blob:` URL a document holds in place of a model too large to travel inside it. */
export const modelUrl = async bytes => byteFileUrl(await writeByteFile(bytes.length, async (from, to) => bytes.subarray(from, to), async () => {}));
export const activeModel = (document, wanted) => {
  const asset = document.assets.find(asset => asset.id === document.activeAssetId);
  return asset !== undefined && (asset.url === wanted.url || assetBytes(asset).equals(wanted.bytes));
};
export const importModel = async wanted => {
  const chooser = page.waitForEvent("filechooser", { timeout: 60_000 });
  chooser.catch(() => {});
  if (wgpu) await press(`${mod}+o`);
  else {
    await openCatalogue();
    await activate(named("treeitem", /^Import 3D model…/));
  }
  await (await chooser).setFiles(wanted.file);
};
