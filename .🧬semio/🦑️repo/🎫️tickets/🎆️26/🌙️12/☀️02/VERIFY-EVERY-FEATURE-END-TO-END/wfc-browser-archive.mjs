import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const origin = new URL(process.argv[2]);
assert.equal(origin.hostname, "127.0.0.1");
assert.equal(origin.protocol, "http:");
origin.searchParams.set("example", "two-room-corridor");
origin.searchParams.set("role", "editor");
const variant = process.env.WFC_PREVIEW_VARIANT;
assert.ok(variant === "wfc2d" || variant === "wfc3d");
const trace = process.env.WFC_BROWSER_RUN;
assert.match(trace ?? "", /^[a-z0-9-]+$/u);
const folder = new URL("./🗑️generated/" + trace + "/", import.meta.url);
const archivePath = fileURLToPath(new URL("wfc-authored-pin.semio-archive", folder));
const hash = data => createHash("sha256").update(data).digest("hex");
const errors = [];
const diagnostics = [];
const evidence = { origin: origin.href, variant, errors };
await mkdir(folder, { recursive: true });

const browser = await chromium.launch(chromiumWebGpu);
const viewport = { width: 1280, height: 720 };
const preview = page => page.getByRole("tabpanel", { name: "Preview", exact: true }).filter({ visible: true });
const palette = page => page.getByRole("dialog").filter({ visible: true });
const accent = [96, 165, 250, 255];

async function open() {
  const context = await browser.newContext({ locale: "en-US", viewport, acceptDownloads: true });
  const page = await context.newPage();
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
    if (diagnostics.length < 60 && /pin|archive|fault|receipt|refus|fail|error/iu.test(message.text())) diagnostics.push([message.type(), message.text()]);
  });
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  const skip = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  await preview(page).or(skip).first().waitFor({ timeout: 120000 });
  if (await skip.isVisible()) await skip.click();
  await preview(page).waitFor({ timeout: 30000 });
  return { context, page };
}

async function surfacePin(page, pinned) {
  const panel = preview(page);
  if (variant === "wfc3d") {
    const world = panel.locator(".semio-world-3d-host[data-instances-json]");
    await world.waitFor({ timeout: 30000 });
    await page.waitForFunction(({ pinned }) => [...document.querySelectorAll(".semio-world-3d-host[data-instances-json]")].some(node => {
      const values = JSON.parse(node.getAttribute("data-instances-json"));
      return pinned ? values.length === 1 && values[0].id === "room-a" && values[0].label === "room-a · room" : values.length === 0;
    }), { pinned }, { timeout: 90000 });
    const instances = JSON.parse(await world.getAttribute("data-instances-json"));
    assert.equal(instances.length, pinned ? 1 : 0);
    return instances.map(({ id, label }) => ({ id, label }));
  }
  await panel.locator(".semio-canvas-2d-host canvas").waitFor({ timeout: 30000 });
  const deadline = performance.now() + 90000;
  for (;;) {
    const box = await panel.boundingBox({ timeout: 10000 });
    const snapshot = box && await page.screenshot({ clip: box, timeout: 15000 }).catch(error => {
      if (error.name !== "TimeoutError") throw error;
      return null;
    });
    let count = 0;
    if (snapshot) {
      const { data } = PNG.sync.read(snapshot);
      for (let offset = 0; offset < data.length; offset += 4) {
        if (accent.every((channel, index) => data[offset + index] === channel)) count++;
      }
      if (pinned ? count >= 1024 : count === 0) return pinned ? accent : [];
    }
    assert.ok(performance.now() < deadline, "the rendered room-a pin did not reach its expected state");
    await page.waitForTimeout(300);
  }
}

async function findCommand(page, query, label) {
  const search = palette(page).locator('[data-slot="command-input"]');
  if (!(await search.isVisible())) await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  await search.fill(query, { timeout: 15000 });
  const item = palette(page).locator('[data-slot="command-item"]').filter({ hasText: label });
  await item.waitFor({ timeout: 15000 });
  return item;
}

let active;
try {
  active = await open();
  evidence.before = await surfacePin(active.page, false);
  const pin = await findCommand(active.page, "Pin Slot", /^Pin Slot/u);
  await pin.click({ timeout: 15000 });
  await active.page.locator('input[id$=".arg.id.input"]').filter({ visible: true }).fill("room-a", { timeout: 15000 });
  await active.page.locator('input[id$=".arg.tileId.input"]').filter({ visible: true }).fill("room", { timeout: 15000 });
  await active.page.getByText("Execute", { exact: true }).filter({ visible: true }).click({ timeout: 15000 });
  evidence.executed = true;
  console.log(variant + " submitted Pin Slot");
  evidence.edited = await surfacePin(active.page, true);
  console.log(variant + " pin visible in Preview");

  const exportControl = await findCommand(active.page, "Export Document", /^Export Document/u);
  const exported = active.page.waitForEvent("download", { timeout: 60000 });
  await exportControl.click();
  const download = await exported;
  assert.match(download.suggestedFilename(), /[.]semio-archive$/u);
  await download.saveAs(archivePath);
  console.log(variant + " exported " + download.suggestedFilename());
  const bytes = await readFile(archivePath);
  const archive = decodeDocumentArchiveBytes(bytes);
  assert.ok(archive.parent_pack.length > 0 && archive.parent_spr.length > 0);
  assert.equal(archive.members.length, 0);
  assert.deepEqual(Buffer.from(encodeDocumentArchiveBytes(archive)), bytes);
  evidence.archive = { bytes: bytes.length, sha256: hash(bytes), parentPack: hash(archive.parent_pack), parentHistory: hash(archive.parent_spr) };
  await active.context.close();

  active = await open();
  evidence.fresh = await surfacePin(active.page, false);
  const importControl = await findCommand(active.page, "Import Document", /^Import Document/u);
  const imported = active.page.waitForEvent("filechooser", { timeout: 30000 });
  await importControl.click();
  await (await imported).setFiles(archivePath);
  console.log(variant + " selected archive in fresh browser");
  evidence.restored = await surfacePin(active.page, true);
  assert.deepEqual(evidence.restored, evidence.edited);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify(evidence));
} finally {
  if (active && !active.page.isClosed()) {
    evidence.body = await active.page.locator("body").innerText({ timeout: 5000 }).catch(() => "");
    evidence.inputs = await active.page.locator('input[id]').evaluateAll(nodes => nodes.map(node => [node.id, node.value])).catch(() => []);
    evidence.controls = await active.page.locator('button, [role="option"], [role="button"]').evaluateAll(nodes => nodes.filter(node => /execute|archive|document/i.test(node.textContent ?? "")).map(node => [node.id, node.getAttribute("role"), node.getAttribute("aria-label"), node.textContent])).catch(() => []);
  }
  await Bun.write(new URL("archive-evidence.json", folder), JSON.stringify({ ...evidence, diagnostics }, null, 2));
  await browser.close();
}
