import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import terminalPanel from "./wfc-terminal-panel-fixture.json";
import { document as corridorDocument } from "../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🟦️.ts";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const variant = process.env.WFC_PREVIEW_VARIANT ?? "wfc3d";
assert.ok(variant === "wfc2d" || variant === "wfc3d");
const worldView = variant === "wfc3d";
const trace = process.env.WFC_BROWSER_RUN ?? "wfc-browser-solve";
assert.match(trace, /^[a-z0-9-]+$/u);
const bootTimeout = Number(process.env.WFC_BROWSER_BOOT_MS ?? 120000);
assert.ok(Number.isInteger(bootTimeout) && bootTimeout > 0 && bootTimeout <= 240000);
const output = new URL("./🗑️generated/" + trace + "/", import.meta.url);
const workspace = new URL("../../../../../../../", import.meta.url);
const fixture = worldView ? JSON.parse(await readFile(new URL("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🧪️tests/🧫️fixtures/🧩️example/🔣️.json", workspace), "utf8")) : undefined;
const example = fixture?.example ?? "two-room-corridor";
if (!origin.searchParams.has("example")) origin.searchParams.set("example", example);
assert.equal(origin.searchParams.get("example"), example);

async function observeBoard(surface, waitMs, accepts) {
  const expires = performance.now() + waitMs;
  let matches = 0;
  while (performance.now() < expires) {
    const pixels = PNG.sync.read(await surface.screenshot({ timeout: 8000 }));
    matches = accepts(pixels) ? matches + 1 : 0;
    if (matches === 2) return pixels;
    await new Promise(resolve => setTimeout(resolve, 300));
  }
  throw new Error("The WFC 2D preview never presented the expected board");
}

function changedPixels(before, after) {
  if (before.width !== after.width || before.height !== after.height) return 0;
  let changed = 0;
  for (let offset = 0; offset < before.data.length; offset += 4) {
    if (before.data.readUInt32LE(offset) !== after.data.readUInt32LE(offset)) changed++;
  }
  return changed;
}

const tileColors = new Map(corridorDocument().tiles.map(tile => [tile.id, tile.media.Vector.paths[0].fill]));
function paintedSlots(image) {
  const y = Math.floor(image.height / 2);
  return ["room-a", "corridor", "room-b"].map((id, index) => {
    const x = Math.floor(image.width * (index * 2 + 1) / 6);
    const rgba = image.data.subarray(4 * (y * image.width + x), 4 * (y * image.width + x) + 4);
    const tile = [...tileColors].find(([, color]) => color && rgba[0] === color.r && rgba[1] === color.g && rgba[2] === color.b && rgba[3] === color.a)?.[0];
    return { id, tile, rgba: [...rgba] };
  });
}

await mkdir(output, { recursive: true });
const browser = await chromium.launch(chromiumWebGpu);
const pages = [
  { locale: "en-US", preview: "Preview", actions: /^Actions/u, solve: "Solve" },
  { locale: "de-DE", preview: "Vorschau", actions: /^Aktionen/u, solve: "Lösen" },
];
const attempts = Number(process.env.WFC_BROWSER_ATTEMPTS ?? 1);
assert.ok(Number.isInteger(attempts) && attempts >= 1 && attempts <= 4);
let failures = 0;
try {
  for (const [index, { locale, preview, actions, solve }] of Array.from({ length: attempts }, () => pages).flat().entries()) {
    const sample = index < pages.length ? locale : locale + "-" + (Math.floor(index / pages.length) + 1);
    const context = await browser.newContext({ locale, viewport: { width: 1280, height: 720 } });
    const page = await context.newPage();
    const errors = [];
    const messages = [];
    const resources = [];
    const streamFrames = [];
    const observations = {};
    const navigations = [];
    page.on("framenavigated", frame => { if (frame === page.mainFrame()) navigations.push(frame.url()); });
    const observedTransitions = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
      if (messages.length < 50) messages.push([message.type(), message.text().slice(0, 1000)]);
    });
    page.on("response", response => {
      if (decodeURI(response.url()).includes("🔌️plugin-modules/") || response.status() >= 400) {
        resources.push({ url: response.url(), status: response.status() });
      }
    });
    page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
    page.on("worker", worker => messages.push(["worker", worker.url()]));
    page.on("websocket", socket => {
      if (new URL(socket.url()).pathname !== "/semio-stream-mux") return;
      socket.on("framereceived", ({ payload }) => {
        if (streamFrames.length < 20) streamFrames.push(String(payload));
      });
      socket.on("socketerror", error => errors.push(String(error)));
    });
    try {
      await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90000 });
      const panel = page.getByRole("tabpanel", { name: preview, exact: true }).filter({ visible: true }).first();
      const introduction = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
      await panel.or(introduction).first().waitFor({ state: "visible", timeout: bootTimeout });
      if (await introduction.isVisible()) await introduction.click();
      const canvasHost = panel.locator(".semio-canvas-2d-host").filter({ visible: true });
      const canvas = canvasHost.locator("canvas");
      let before;
      if (!worldView) {
        await canvas.waitFor({ state: "visible", timeout: 30000 });
        observations.surfaceId = await canvasHost.getAttribute("data-surface-id");
        assert.ok(observations.surfaceId, "the preview has a live canvas surface identity");
        before = await observeBoard(panel, 12000, ({data}) =>
          data.some((byte, index) => byte !== data[index % 4]));
      }
      await panel.getByRole("button", { name: actions }).first().click({ timeout: 15000 });
      await page.evaluate(() => {
        const transitions = [];
        globalThis.__wfcAcceptanceTransitions = transitions;
        const observe = () => {
          if (transitions.length >= 128) return;
          const text = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')]
            .filter(node => node.getClientRects().length > 0)
            .map(node => [node.getAttribute("data-ui-node-key"), node.textContent]);
          const world = [...document.querySelectorAll(".semio-world-3d-host")]
            .map(node => [node.getAttribute("data-surface-id"), node.getAttribute("data-status-json"), node.getAttribute("data-instances-json")]);
          const value = JSON.stringify({ text, world });
          if (transitions.at(-1)?.value !== value) transitions.push({ ms: performance.now(), value });
        };
        new MutationObserver(observe).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["data-status-json", "data-instances-json"] });
        observe();
      });
      await panel.getByRole("button", { name: solve, exact: true }).first().click({ timeout: 15000 });
      const toolRunTab = page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first();
      const progress = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').filter({ visible: true });
      await toolRunTab.waitFor({ timeout: 15000 });
      if (await toolRunTab.getAttribute("data-active") !== "true" && await progress.count() === 0) {
        await toolRunTab.click({ timeout: 15000 });
      }
      const { state, label } = terminalPanel.locales[locale];
      const terminalStatus = `${state} · ${label} (${terminalPanel.stage}/${terminalPanel.stages})`;
      const completedStatus = await page.waitForFunction(expected =>
        globalThis.__wfcAcceptanceTransitions.some(({ value }) =>
          JSON.parse(value).text.some(([, status]) => status === expected)), terminalStatus, { timeout: 90000 });
      observations.panelOpened = await completedStatus.jsonValue();
      observations.finalized = terminalStatus;
      if (worldView) {
        const world = panel.locator(`.semio-world-3d-host[data-instances-json][data-status-json*='Solved ${fixture.slots} of ${fixture.slots} slots.']`);
        try {
          await world.waitFor({ timeout: 30000 });
        } catch (error) {
          const previewState = () => page.evaluate(() => ({
            worlds: [...document.querySelectorAll(".semio-world-3d-host")].map(node => ({
              surface: node.getAttribute("data-surface-id"),
              status: node.getAttribute("data-status-json"),
              instances: JSON.parse(node.getAttribute("data-instances-json") ?? "[]").length,
            })),
            tasks: [...document.querySelectorAll("[data-semio-task-manager-task]")].map(node => ({
              id: node.getAttribute("data-semio-task-manager-task"),
              state: node.getAttribute("data-semio-task-manager-state"),
              visible: node.getClientRects().length > 0,
            })),
          }));
          observations.resultTimeout = await previewState();
          await page.keyboard.press("Escape");
          const tasks = page.locator('[id="os.task-manager"]').filter({ visible: true }).first();
          if (await tasks.isVisible()) await tasks.click({ timeout: 3000 }).catch(() => {});
          await world.waitFor({ timeout: 3000 }).catch(() => {});
          observations.afterOpeningTasks = await previewState();
          throw error;
        }
        const instances = JSON.parse(await world.getAttribute("data-instances-json"));
        assert.equal(instances.length, fixture.slots, "the preview has one instance for each solved slot");
        observations.assignments = Object.fromEntries(instances.map(({ id, label }) => {
          assert.ok(label.startsWith(id + " · "));
          return [id, label.slice(id.length + " · ".length)];
        }));
        assert.deepEqual(observations.assignments, fixture.assignments, "the hosted preview matches the authored assignment");
      } else {
        await panel.getByRole("button", { name: actions }).first().click({ timeout: 15000 });
        await page.mouse.move(2, 2);
        await observeBoard(panel, 30000, image => {
          observations.canvas = { width: image.width, height: image.height, changed: changedPixels(before, image), slots: paintedSlots(image) };
          const [left, middle, right] = observations.canvas.slots.map(slot => slot.tile);
          return observations.canvas.changed >= 64 && left !== undefined && middle !== undefined && left === right && left !== middle;
        });
      }
      assert.ok(resources.some(response => response.status === 200 && decodeURI(response.url).includes("🀄️wfc/") && /[.]wasm(?:[?]|$)/u.test(response.url)), "the browser loaded WFC WebAssembly");
      assert.deepEqual(errors, [], "the hosted solve completed without browser errors");
      assert.equal(navigations.length, 1, "the host did not reload during the solve");
      console.log(locale + " " + variant + " solve reached " + observations.finalized + " and rendered the result");
    } catch (error) {
      failures++;
      console.error(locale, String(error));
    } finally {
      const text = await page.locator("body").innerText({ timeout: 3000 }).catch(() => "");
      observedTransitions.push(...await page.evaluate(() => globalThis.__wfcAcceptanceTransitions ?? []).catch(() => []));
      await writeFile(new URL(sample + ".json", output), JSON.stringify({ text, errors, messages, resources, streamFrames, observations, observedTransitions, navigations }, null, 2));
      await page.screenshot({ path: fileURLToPath(new URL(sample + ".png", output)), timeout: 8000 }).catch(() => {});
      await context.close();
    }
  }
} finally {
  await browser.close();
}
process.exitCode = failures > 0 ? 1 : 0;
