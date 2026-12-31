import assert from "node:assert/strict";
import sharp from "sharp";
import { execFile } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { chromium, type Browser, type Page } from "playwright";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { browserArgs, composite, readDownload } from "../🔬️raster-check-driver.ts";
import { boot, menu, pixels } from "./raster-archive-gate.ts";
import fixture from "../psd-mounted-acceptance.json";
import blendFixture from "../psd-pixel-blend.json";
import { editablePsdLayersV1 } from "./raster-editable-psd-gate.ts";
import { currentRasterDocumentIdV1, waitForDocumentOpening, waitForNewRasterDocumentV1 } from "./raster-opening-gate.ts";
import { rasterPsdFlatFixtureV1 } from "./raster-psd-gate.ts";
import rawPsd from "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.json" with { type: "json" };
import rlePsb from "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb8-rle.json" with { type: "json" };

const ticket = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const generated = resolve(ticket, "🗑️generated");
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const run = promisify(execFile);

type Layer = Parameters<typeof editablePsdLayersV1>[0][number];

async function chooseNaturalPsd(page: Page, name: string, bytes: Buffer): Promise<void> {
  const pending = page.waitForEvent("filechooser", { timeout: 15_000 });
  await page.keyboard.press("ControlOrMeta+O");
  const chooser = await pending.catch(() => { throw new Error("PSD integration missing: normal Open did not open a file chooser"); });
  const extension = name.endsWith(".psb") ? ".psb" : ".psd";
  const accept = (await chooser.element().getAttribute("accept") ?? "").split(",").map(value => value.trim());
  assert.ok(accept.includes(extension), `Normal Open must advertise ${extension} (${accept.join(",")})`);
  await chooser.setFiles({ name, mimeType: "image/vnd.adobe.photoshop", buffer: bytes });
}

async function openPsd(page: Page, name: string, bytes: Buffer): Promise<void> {
  await chooseNaturalPsd(page, name, bytes);
  const adopted = await page.waitForFunction(({ selector, group, layer, base }) => {
    const visit = (rows: Layer[]): Layer[] => rows.flatMap(row => [row, ...visit(row.children ?? [])]);
    const surfaces = [...document.querySelectorAll(selector)];
    return surfaces.some(surface => {
      const all = visit(JSON.parse(surface.getAttribute("data-layers-json") ?? "[]"));
      return [group, layer, base].every(name => all.some(row => row.name === name));
    });
  }, { selector: composite, group: fixture.group, layer: fixture.layer.name, base: fixture.base.name }, { timeout, polling: 250 }).catch(async cause => {
    const notices = await page.locator("[data-notice-code],[role=alert]").allTextContents();
    throw new Error(`PSD integration missing or failed: normal Open did not publish the named layers; notices: ${JSON.stringify(notices)}`, { cause });
  });
  await adopted.dispose();
  await waitForDocumentOpening(page, timeout);
}

async function stack(page: Page): Promise<Layer[]> {
  const surfaces = await page.locator(composite).evaluateAll(nodes => nodes.map(node => JSON.parse(node.getAttribute("data-layers-json") ?? "[]") as Layer[]));
  const rows = surfaces.find(rows => rows.some(row => row.name === fixture.group) && rows.some(row => row.name === fixture.base.name));
  assert.ok(rows, "An adopted Raster surface must expose the imported PSD tree");
  return rows;
}

function layerTree(rows: Layer[]) {
  const editable = editablePsdLayersV1(rows);
  assert.ok(editable, "The opened PSD must retain two named editable sources, group order, and a separate mask");
  return editable;
}

async function checkPixels(page: Page, expected: number[]): Promise<void> {
  const actual = await pixels(page);
  assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [fixture.width, fixture.height, 4]);
  assert.deepEqual([...actual.data], expected, "Rendered PNG export must match the independent fixture pixels");
}

async function hideLayer(page: Page, group: Layer, layer: Layer): Promise<void> {
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const row = page.locator(`[role="treeitem"][id$=${JSON.stringify(layer.id)}]`).filter({ visible: true }).first();
  if (!await row.isVisible()) await artifact.press("Enter");
  const groupRow = page.locator(`[role="treeitem"][id$=${JSON.stringify(group.id)}]`).filter({ visible: true }).first();
  if (!await row.isVisible() && await groupRow.getAttribute("aria-expanded") === "false") await groupRow.press("ArrowRight");
  await row.waitFor({ timeout });
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  const toggle = page.locator('[id$=".visible.input"]:visible').first();
  await toggle.waitFor({ timeout });
  assert.equal(await toggle.getAttribute("aria-pressed"), "true");
  await toggle.focus();
  await page.keyboard.press("Space");
  await page.waitForFunction(({ selector, id }) => {
    const visit = (rows: Layer[]): Layer[] => rows.flatMap(row => [row, ...visit(row.children ?? [])]);
    return [...document.querySelectorAll(selector)].some(surface => visit(JSON.parse(surface.getAttribute("data-layers-json") ?? "[]")).some(row => row.id === id && row.visible === false));
  }, { selector: composite, id: layer.id }, { timeout, polling: 250 });
}

async function exportPsd(page: Page): Promise<Buffer> {
  await page.locator("[role=menubar] button").filter({ hasText: /^File$/ }).first().click();
  const item = page.getByRole("menu").getByRole("menuitem", { name: /\bExport (?:Photoshop|PSD)\b/iu }).first();
  assert.ok(await item.isVisible(), "PSD integration missing: File menu has no Export Photoshop/PSD command");
  const pending = page.waitForEvent("download", { timeout });
  await item.click();
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  const staged = await Promise.race([pending.then(() => false), execute.waitFor({ timeout }).then(() => true)]);
  if (staged) await execute.click();
  const file = await pending;
  assert.match(file.suggestedFilename(), /\.psd$/iu);
  return readDownload(file);
}

async function savePsd(page: Page): Promise<Buffer> {
  const pending = page.waitForEvent("download", { timeout });
  await menu(page, "File", "Save File");
  const file = await pending;
  assert.match(file.suggestedFilename(), /\.psd$/iu);
  await page.locator('[data-notice-code="shell.documentTransfer.file-saved"], [data-notice-code="shell.documentTransfer.file-saved-converted"]').filter({ visible: true }).last().waitFor({ timeout });
  return readDownload(file);
}

async function openCompositePhotoshop(browser: Browser, origin: string): Promise<void> {
  for (const [format, law] of [["psd", rawPsd], ["psb", rlePsb]] as const) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1360, height: 900 }, acceptDownloads: true });
    try {
      const page = await context.newPage();
      await boot(page, origin);
      const original = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite }, { timeout, polling: 250 });
      const previous = await original.jsonValue();
      assert.ok(previous, "The original Raster document needs a visible identity");
      await original.dispose();
      await chooseNaturalPsd(page, `composite.${format}`, await rasterPsdFlatFixtureV1(format));
      const replacement = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite, previous }, { timeout, polling: 250 });
      const id = await replacement.jsonValue();
      await replacement.dispose();
      await waitForDocumentOpening(page, timeout);
      const active = await page.waitForFunction(({ selector, id }) => {
        for (const surface of document.querySelectorAll(selector)) {
          if (surface.closest("[data-surface-document-id]")?.getAttribute("data-surface-document-id") !== id) continue;
          const rows = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]") as Layer[];
          if (rows.length === 1 && rows[0]?.imageKey) return rows;
        }
        return null;
      }, { selector: composite, id }, { timeout, polling: 250 });
      await active.dispose();
      const [red, green, blue] = law.composite.map(channel => Buffer.from(channel, "hex"));
      const actual = await pixels(page);
      assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [law.width, law.height, 4]);
      for (let at = 0; at < law.width * law.height; at++) {
        assert.deepEqual([...actual.data.subarray(at * 4, at * 4 + 4)], [red![at], green![at], blue![at], 255]);
      }
    } finally { await context.close(); }
  }
}

async function saveBlankPhotoshop(browser: Browser, origin: string): Promise<void> {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1360, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await boot(page, origin);
    await menu(page, "File", "New");
    await waitForNewRasterDocumentV1(page, "en-US", timeout);
    const bytes = await savePsd(page);
    assert.equal(bytes.subarray(0, 4).toString("ascii"), "8BPS");
    assert.equal(bytes.readUInt16BE(4), 1);
    assert.equal(bytes.readUInt16BE(12), 4);
    const height = bytes.readUInt32BE(14), width = bytes.readUInt32BE(18);
    let at = 26;
    for (let section = 0; section < 2; section++) { const length = bytes.readUInt32BE(at); at += 4 + length; }
    const layers = bytes.readUInt32BE(at); at += 4;
    assert.equal(bytes.readUInt32BE(at), 0, "Blank Save must have no layer records");
    at += layers;
    assert.equal(bytes.readUInt16BE(at), 0, "Blank Save must contain raw merged planes");
    assert.equal(bytes.length - at - 2, width * height * 4);
    assert.ok(bytes.subarray(at + 2).every(value => value === 0), "Blank Save must retain a transparent canvas");
    const previous = await page.evaluate(currentRasterDocumentIdV1, { selector: composite });
    assert.ok(previous);
    await chooseNaturalPsd(page, "blank.psd", bytes);
    const replacement = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite, previous }, { timeout, polling: 250 });
    const id = await replacement.jsonValue();
    await replacement.dispose();
    await waitForDocumentOpening(page, timeout);
    const active = await page.waitForFunction(({ selector, id }) => {
      for (const surface of document.querySelectorAll(selector)) {
        if (surface.closest("[data-surface-document-id]")?.getAttribute("data-surface-document-id") !== id) continue;
        const rows = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]") as Layer[];
        if (rows.length === 1 && rows[0]?.imageKey) return true;
      }
      return false;
    }, { selector: composite, id }, { timeout, polling: 250 });
    await active.dispose();
    const result = await pixels(page);
    assert.deepEqual([result.info.width, result.info.height, result.info.channels], [width, height, 4]);
    assert.ok(result.data.every(value => value === 0), "Reopened blank Save must stay transparent");
  } finally { await context.close(); }
}


async function verifyPixelBlendRoundTrips(browser: Browser, origin: string): Promise<void> {
  const u16 = (n: number) => { const b = Buffer.alloc(2); b.writeUInt16BE(n); return b; };
  const u32 = (n: number) => { const b = Buffer.alloc(4); b.writeUInt32BE(n); return b; };
  const sized = (b: Buffer) => Buffer.concat([u32(b.length), b]);
  const rect = Buffer.concat([u32(0), u32(0), u32(1), u32(1)]);
  const base = Buffer.from(blendFixture.base), front = Buffer.from(blendFixture.front);
  for (const [mode, key] of [["multiply", "mul "], ["screen", "scrn"]] as const) {
    const expected = await sharp(base, { raw: { width: 1, height: 1, channels: 4 } }).composite([{ input: front, raw: { width: 1, height: 1, channels: 4 }, blend: mode }]).raw().toBuffer();
    assert.deepEqual([...expected], blendFixture[mode], mode + " Sharp oracle must match the neutral fixture");
    const record = (name: string, key: string, rgba: Buffer) => {
      const n = Buffer.from(name), nameField = Buffer.concat([Buffer.from([n.length]), n, Buffer.alloc((4 - (n.length + 1) % 4) % 4)]);
      const channelInfo = Buffer.concat([0, 1, 2, 65535].map(id => Buffer.concat([u16(id), u32(3)])));
      const extra = Buffer.concat([u32(0), u32(0), nameField]);
      return { header: Buffer.concat([rect, u16(4), channelInfo, Buffer.from("8BIM" + key), Buffer.from([255, 0, 0, 0]), sized(extra)]), planes: Buffer.concat([0, 1, 2, 3].map(i => Buffer.from([0, 0, rgba[i]]))) };
    };
    const a = record("Blend base", "norm", base), b = record("Blend top", key, front);
    const info = Buffer.concat([Buffer.from([255, 254]), a.header, b.header, a.planes, b.planes]);
    const padded = Buffer.concat([info, Buffer.alloc((4 - info.length % 4) % 4)]);
    const header = Buffer.concat([Buffer.from("8BPS"), u16(1), Buffer.alloc(6), u16(4), u32(1), u32(1), u16(8), u16(3)]);
    const input = Buffer.concat([header, u32(0), u32(0), sized(Buffer.concat([sized(padded), u32(0)])), u16(0), expected]);
    const recordKeys = (bytes: Buffer) => {
      let at = 26; for (let i = 0; i < 2; i++) { const size = bytes.readUInt32BE(at); at += 4 + size; }
      at += 4; const extent = bytes.readUInt32BE(at); at += 4; const end = at + extent;
      const count = Math.abs(bytes.readInt16BE(at)); at += 2; const keys: string[] = [];
      for (let i = 0; i < count; i++) { at += 16; const channels = bytes.readUInt16BE(at); at += 2 + channels * 6; assert.equal(bytes.toString("ascii", at, at + 4), "8BIM"); keys.push(bytes.toString("ascii", at + 4, at + 8)); at += 12; const extra = bytes.readUInt32BE(at); at += 4 + extra; assert.ok(at <= end); }
      return keys;
    };
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
    try {
      const page = await context.newPage(); await boot(page, origin);
      const open = async (name: string, bytes: Buffer) => {
        const original = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite }, { timeout, polling: 250 });
        const previous = await original.jsonValue(); await original.dispose();
        await chooseNaturalPsd(page, name, bytes);
        const replacement = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite, previous }, { timeout, polling: 250 });
        const id = await replacement.jsonValue(); await replacement.dispose();
        await page.waitForFunction(({ selector, id }) => [...document.querySelectorAll(selector)].some(surface => {
          if (surface.closest("[data-surface-document-id]")?.getAttribute("data-surface-document-id") !== id) return false;
          const rows = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]");
          return rows.some((row: Layer) => row.name === "Blend base") && rows.some((row: Layer) => row.name === "Blend top");
        }), { selector: composite, id }, { timeout });
        await waitForDocumentOpening(page, timeout);
        const rendered = await pixels(page); assert.deepEqual(rendered.data, expected, mode + " composite must match Sharp");
      };
      await open("blend-" + mode + ".psd", input);
      const saved = await savePsd(page); assert.deepEqual(recordKeys(saved).sort(), ["norm", key].sort(), mode + " Save must retain its Photoshop blend key");
      await open("reopened-" + mode + ".psd", saved);
    } finally { await context.close(); }
  }
}

/** 🥞 Exercises normal Open and Raster PSD download through their mounted owners. */
export async function verifyRasterPsdOpenAndExportV1(browser: Browser, origin: string): Promise<void> {
  await verifyPixelBlendRoundTrips(browser, origin);
  await saveBlankPhotoshop(browser, origin);
  await openCompositePhotoshop(browser, origin);
  await mkdir(generated, { recursive: true });
  const work = await mkdtemp(resolve(generated, "psd-round-trip-"));
  const fixtureName = "psd-mounted-acceptance.psd", exportedName = "psd-mounted-export.psd";
  const repository = resolve(ticket, "../../../../../../..");
  const errors: string[] = [];
  const withDocument = async <Result>(name: string, bytes: Buffer, check: (page: Page) => Promise<Result>): Promise<Result> => {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
    try {
      const page = await context.newPage();
      page.on("pageerror", error => errors.push(error.message));
      await boot(page, origin);
      await openPsd(page, name, bytes);
      return await check(page);
    } finally { await context.close(); }
  };
  try {
    await run("repo", ["tools", "exec", "--light", "python", "--", resolve(ticket, "psd-mounted-input.py"), work], { cwd: repository, timeout });
    const outputs = await withDocument(fixtureName, await readFile(resolve(work, fixtureName)), async page => {
      const tree = layerTree(await stack(page));
      assert.equal(tree.top.visible, true);
      await checkPixels(page, fixture.initialRgba);
      await hideLayer(page, tree.group, tree.top);
      const edited = layerTree(await stack(page));
      assert.equal(edited.top.visible, false);
      assert.equal(edited.top.id, tree.top.id);
      assert.equal(edited.top.mask?.imageKey, tree.top.mask?.imageKey);
      await checkPixels(page, fixture.editedRgba);
      const saved = await savePsd(page);
      const exported = await exportPsd(page);
      return { saved, exported };
    });
    assert.deepEqual(outputs.saved, outputs.exported, "Natural Save and explicit PSD export must encode the same immutable revision");
    for (const [name, bytes] of [["psd-mounted-natural-save.psd", outputs.saved], [exportedName, outputs.exported]] as const) {
      const output = resolve(work, name);
      await writeFile(output, bytes);
      await run("repo", ["tools", "exec", "--light", "python", "--", resolve(ticket, "psd-mounted-decode.py"), output, "--edited"], { cwd: repository, timeout });
      await withDocument(name, bytes, async page => {
        assert.equal(layerTree(await stack(page)).top.visible, false);
        await checkPixels(page, fixture.editedRgba);
      });
    }
    assert.deepEqual(errors, [], "The mounted PSD journey must not raise page errors");
  } finally { await rm(work, { recursive: true, force: true }); }
}

/** 🏗 Runs the PSD Open and export gate on a named packed checkout. */
export async function verifyRasterPsdMounted(folder: string): Promise<void> {
  const { server, origin } = await serveStaticSite(resolve(folder));
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch({ headless: true, args: browserArgs });
    await verifyRasterPsdOpenAndExportV1(browser, origin);
  } finally {
    await browser?.close();
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  assert.equal(process.argv.length, 3, "Provide the absolute path to a packed Raster site");
  await verifyRasterPsdMounted(process.argv[2]!);
  console.log("Passed mounted PSD Open, edit, natural Save, export, independent decode and reopen");
}
