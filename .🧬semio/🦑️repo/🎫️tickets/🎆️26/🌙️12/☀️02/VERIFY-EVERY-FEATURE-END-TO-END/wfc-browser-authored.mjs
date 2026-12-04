import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const variant = process.env.WFC_PREVIEW_VARIANT;
const plans = {
  bitmap: { example: "rooms-16", actionPanel: "Output", resultPanel: "Output", surface: ".semio-canvas-2d-host" },
  grid2d: { example: "terrain", actionPanel: "Preview", resultPanel: "Preview", surface: ".semio-canvas-2d-host" },
  grid3d: { example: "blocks", actionPanel: "Grid", resultPanel: "Preview", surface: ".semio-world-3d-host" },
};
const plan = plans[variant];
assert.ok(plan);
const origin = new URL(process.argv[2]);
assert.equal(origin.hostname, "127.0.0.1");
origin.searchParams.set("example", plan.example);
origin.searchParams.set("role", "editor");
const run = process.env.WFC_BROWSER_RUN;
assert.match(run, /^[a-z0-9-]+$/u);
const output = new URL("./🗑️generated/" + run + "/", import.meta.url);

const browser = await chromium.launch(chromiumWebGpu);
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1280, height: 720 } });
await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const page = await context.newPage();
const observations = { variant, example: plan.example, origin: origin.href, errors: [], navigation: [], assets: [], console: [] };
page.on("console", message => { if (["error", "warning"].includes(message.type()) && observations.console.length < 60) observations.console.push(message.text()); });
page.on("pageerror", error => observations.errors.push(String(error)));
page.on("framenavigated", frame => { if (frame === page.mainFrame()) observations.navigation.push(frame.url()); });
page.on("response", response => { if (decodeURI(response.url()).includes("/🀄️wfc/") && response.url().includes(".wasm")) observations.assets.push({ url: response.url(), status: response.status() }); });
const locatePanel = name => page.getByRole("tabpanel", { name, exact: true }).filter({ visible: true }).first();
const actions = locatePanel(plan.actionPanel);
const result = locatePanel(plan.resultPanel);
const surface = result.locator(plan.surface).filter({ visible: true }).first();
const statuses = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').filter({ visible: true });

function pixelDifference(before, after, centeredOutput = false) {
  if (before.width !== after.width || before.height !== after.height) return 0;
  let changed = 0;
  const left = centeredOutput ? Math.ceil(before.width * 0.52) : 0;
  const right = centeredOutput ? Math.floor(before.width * 0.78) : before.width;
  const top = centeredOutput ? Math.ceil(before.height * 0.51) : 0;
  const bottom = centeredOutput ? Math.floor(before.height * 0.75) : before.height;
  for (let y = top; y < bottom; y++) {
    for (let x = left; x < right; x++) {
      const offset = (y * before.width + x) * 4;
      if (before.data.readUInt32LE(offset) !== after.data.readUInt32LE(offset)) changed++;
    }
  }
  return changed;
}

async function scene() {
  const attributes = await surface.evaluate(node => ({ instances: node.getAttribute("data-instances-json"), status: node.getAttribute("data-status-json"), attributes: node.getAttributeNames(), canvases: node.querySelectorAll("canvas").length }));
  observations.surface = { ...attributes, instances: attributes.instances?.length };
  const values = attributes.instances;
  return values === null ? [] : JSON.parse(values);
}

try {
  await mkdir(output, { recursive: true });
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  const intro = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  await actions.or(intro).first().waitFor({ state: "visible", timeout: 160000 });
  if (await intro.isVisible()) await intro.click();
  await surface.waitFor({ timeout: 30000 });
  const toolRuns = page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first();
  if (await toolRuns.isVisible() && await toolRuns.getAttribute("data-active") !== "true") await toolRuns.click();
  await page.evaluate(() => {
    const states = [];
    globalThis.__wfcAuthoredRunStates = states;
    const observe = () => {
      if (states.length >= 100) return;
      const visible = node => node.getClientRects().length > 0;
      const status = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].filter(visible).map(node => node.textContent);
      const abort = [...document.querySelectorAll('button[data-ui-node-key$=".toolRunAbort"]')].some(node => visible(node) && !node.disabled);
      const value = JSON.stringify({ status, abort });
      if (states.at(-1)?.value !== value) states.push({ clock: Date.now(), value });
    };
    new MutationObserver(observe).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["disabled"] });
    observe();
  });
  await page.mouse.move(2, 2);
  const beforeFrame = variant === "grid3d" ? null : await surface.screenshot({ timeout: 12000 });
  const before = beforeFrame === null ? await scene() : PNG.sync.read(beforeFrame);
  const menu = actions.getByRole("button", { name: /^Actions/u }).first();
  await menu.click({ timeout: 15000 });
  await actions.getByRole("button", { name: "Solve", exact: true }).first().click({ timeout: 15000 });
  if (process.env.WFC_AUTHORED_SWITCH_FOCUS === "1") {
    const grid = locatePanel("Grid");
    await grid.locator(".semio-canvas-2d-host").first().click({ position: { x: 120, y: 120 }, timeout: 10000 });
    observations.focusAfterSolve = await grid.evaluate(node => ({ active: node.contains(document.activeElement), className: node.className }));
  }
  if (await toolRuns.isVisible() && await toolRuns.getAttribute("data-active") !== "true" && await statuses.count() === 0) await toolRuns.click();
  if (process.env.WFC_AUTHORED_CANCEL === "1") {
    const abort = page.locator('button[data-ui-node-key$=".toolRunAbort"]').filter({ visible: true }).first();
    await abort.click({ timeout: 90000 });
    observations.final = await statuses.filter({ hasText: /^(Aborted|Cancelled|Canceled)/u }).first().innerText({ timeout: 90000 });
    assert.equal(observations.navigation.length, 1);
    assert.deepEqual(observations.errors, []);
    assert.ok(observations.assets.some(asset => asset.status === 200));
    if (process.env.WFC_AUTHORED_RESTART === "1") {
      await page.mouse.move(2, 2);
      const afterFrame = await surface.screenshot({ timeout: 12000 });
      await writeFile(new URL("before-solve.png", output), beforeFrame);
      await writeFile(new URL("after-abort.png", output), afterFrame);
      const afterAbort = PNG.sync.read(afterFrame);
      observations.abortedPixelChanges = pixelDifference(before, afterAbort, true);
      observations.abortedSurfaceSize = { before: [before.width, before.height], after: [afterAbort.width, afterAbort.height] };
      await page.getByRole("button", { name: "Start", exact: true }).filter({ visible: true }).first().click({ timeout: 30000 });
      const runningAgain = statuses.filter({ hasText: /^Running/u }).first();
      observations.restart = await runningAgain.innerText({ timeout: 90000 });
      const runKey = await runningAgain.getAttribute("data-ui-node-key");
      const restarted = page.locator("[data-ui-node-key=" + JSON.stringify(runKey) + "]");
      if (process.env.WFC_AUTHORED_COMPLETE_RESTART === "1") {
        observations.restartFinal = await restarted.filter({ hasText: /^Finalized/u }).innerText({ timeout: 180000 });
        const deadline = performance.now() + 30000;
        while (performance.now() < deadline) {
          observations.restartPixelChanges = pixelDifference(before, PNG.sync.read(await surface.screenshot({ timeout: 8000 })), true);
          if (observations.restartPixelChanges >= 64) break;
          await new Promise(resolve => setTimeout(resolve, 300));
        }
        assert.ok(observations.restartPixelChanges >= 64, "restarted solve must update the output canvas");
        assert.doesNotMatch(observations.console.join("\n"), /native-return-refused|does not own action/iu);
      } else {
        await abort.click({ timeout: 30000 });
        observations.restartAborted = await restarted.filter({ hasText: /^(Aborted|Cancelled|Canceled)/u }).innerText({ timeout: 90000 });
      }
      assert.equal(observations.navigation.length, 1);
      assert.deepEqual(observations.errors, []);
    }
    console.log(JSON.stringify({ variant, example: plan.example, aborted: observations.final }));
  } else {
  observations.final = await statuses.filter({ hasText: /^Finalized/u }).first().innerText({ timeout: variant === "bitmap" ? 180000 : 90000 });
  await page.mouse.move(2, 2);
  const end = performance.now() + 30000;
  while (performance.now() < end) {
    if (variant === "grid3d") {
      observations.instancesBefore = before.length;
      observations.instances = await scene();
      if (observations.instances.length > before.length) break;
    } else {
      observations.changedPixels = pixelDifference(before, PNG.sync.read(await surface.screenshot({ timeout: 8000 })), variant === "bitmap");
      if (observations.changedPixels >= 64) break;
    }
    await new Promise(resolve => setTimeout(resolve, 300));
  }
  if (variant === "grid3d") {
    const db = new Database(":memory:");
    try {
      const expected = db.query(`
        WITH axis(n) AS (VALUES (0), (1), (2), (3))
        SELECT printf('%d:%d:%d', x.n, y.n, z.n) AS cell
        FROM axis AS x CROSS JOIN axis AS y CROSS JOIN axis AS z
        WHERE y.n < 3 AND (x.n, y.n, z.n) <> (3, 2, 3)
        ORDER BY cell
      `).all().map(row => row.cell);
      assert.deepEqual(observations.instances.map(instance => instance.id).sort(), expected);
      assert.match(observations.instances.find(instance => instance.id === "0:0:0").meshId, /floor$/u);
      assert.deepEqual(JSON.parse(observations.surface.status), { state: "solved", solved: expected.length, cells: expected.length, seed: 7 });
    } finally {
      db.close();
    }
  }
  else assert.ok(observations.changedPixels >= 64, "the preview must present a changed solution canvas");
  const roles = page.locator('[id="playground.navbar.roles"]');
  const viewer = roles.locator('[data-role="viewer"]'), editor = roles.locator('[data-role="editor"]');
  await viewer.click({ timeout: 10000 });
  await surface.waitFor({ timeout: 30000 });
  await viewer.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  if (variant !== "bitmap") await page.getByRole("tabpanel", { name: "Grid", exact: true }).waitFor({ state: "detached", timeout: 20000 });
  const viewerMenu = result.getByRole("button", { name: /^Actions/u }).first();
  if (await viewerMenu.isVisible()) await viewerMenu.click({ timeout: 10000 });
  assert.equal(await result.getByRole("button", { name: "Solve", exact: true }).count(), 0);
  await editor.click({ timeout: 10000 });
  await actions.waitFor({ timeout: 30000 });
  await editor.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  observations.roles = ["editor", "viewer", "editor"];
  assert.doesNotMatch(observations.console.join("\n"), /native-return-refused|role switch .*failed/u);
  assert.equal(observations.navigation.length, 1);
  assert.deepEqual(observations.errors, []);
  assert.ok(observations.assets.some(asset => asset.status === 200));
  console.log(JSON.stringify({variant, example: plan.example, finalized: observations.final, changedPixels: observations.changedPixels, instances: observations.instances?.length}));
  }
} finally {
  observations.states = await page.evaluate(() => globalThis.__wfcAuthoredRunStates ?? []).catch(() => []);
  observations.visible = await page.locator("body").innerText({ timeout: 4000 }).catch(() => "");
  await writeFile(new URL("authored-evidence.json", output), JSON.stringify(observations, null, 2));
  await page.screenshot({ path: fileURLToPath(new URL("authored.png", output)), timeout: 8000 }).catch(() => {});
  await context.close();
  await browser.close();
}
