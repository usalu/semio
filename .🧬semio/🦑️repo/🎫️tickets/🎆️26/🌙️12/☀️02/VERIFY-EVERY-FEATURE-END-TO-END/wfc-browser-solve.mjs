import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const trace = process.env.WFC_BROWSER_RUN ?? "wfc-browser-solve";
assert.match(trace, /^[a-z0-9-]+$/u);
const bootTimeout = Number(process.env.WFC_BROWSER_BOOT_MS ?? 120000);
assert.ok(Number.isInteger(bootTimeout) && bootTimeout > 0 && bootTimeout <= 240000);
const output = new URL("./🗑️generated/" + trace + "/", import.meta.url);
const workspace = new URL("../../../../../../../", import.meta.url);
const fixture = JSON.parse(await readFile(new URL("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🧪️tests/🧫️fixtures/🧩️example/🔣️.json", workspace), "utf8"));
assert.equal(fixture.example, origin.searchParams.get("example") ?? "two-room-corridor");
await mkdir(output, { recursive: true });
const browser = await chromium.launch(chromiumWebGpu);
const pages = [
  { locale: "en-US", preview: "Preview", actions: /^Actions/u, solve: "Solve", collapsed: "Collapsed", complete: /^Complete, ready to finalize/u, finalized: /^Finalized/u },
  { locale: "de-DE", preview: "Vorschau", actions: /^Aktionen/u, solve: "Lösen", collapsed: "Kollabiert", complete: /^Fertig, bereit zum Abschließen/u, finalized: /^Abgeschlossen/u },
];
let failures = 0;
try {
  for (const { locale, preview, actions, solve, collapsed, complete, finalized } of pages) {
    const context = await browser.newContext({ locale });
    const page = await context.newPage();
    const errors = [];
    const messages = [];
    const resources = [];
    const streamFrames = [];
    const observations = {};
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
      await panel.getByRole("button", { name: actions }).first().click({ timeout: 15000 });
      await panel.getByRole("button", { name: solve, exact: true }).first().click({ timeout: 15000 });
      await page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first().click({ timeout: 15000 });
      const progress = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').filter({ visible: true });
      observations.panelOpened = true;
      const completion = progress.filter({ hasText: complete }).first();
      await completion.waitFor({ timeout: 90000 });
      observations.completion = await completion.innerText();
      await page.getByText(collapsed, { exact: true }).filter({ visible: true }).first().waitFor({ timeout: 90000 });
      const scope = (await completion.getAttribute("data-ui-node-key")).slice(0, -".status".length);
      await page.locator(`[data-ui-node-key="${scope}.toolRunFinalize"]`).click({ timeout: 15000 });
      const finalStatus = page.locator(`[data-ui-node-key="${scope}.status"]`).filter({ hasText: finalized, visible: true });
      await finalStatus.waitFor({ timeout: 90000 });
      observations.finalized = await finalStatus.innerText();
      const world = panel.locator(`.semio-world-3d-host[data-instances-json][data-status-json*='Solved ${fixture.slots} of ${fixture.slots} slots.']`);
      await world.waitFor({ timeout: 30000 });
      const instances = JSON.parse(await world.getAttribute("data-instances-json"));
      assert.equal(instances.length, fixture.slots, "the preview has one instance for each solved slot");
      observations.assignments = Object.fromEntries(instances.map(({ id, label }) => {
        assert.ok(label.startsWith(id + " · "));
        return [id, label.slice(id.length + " · ".length)];
      }));
      assert.deepEqual(observations.assignments, fixture.assignments, "the hosted preview matches the authored assignment");
      assert.ok(resources.some(response => response.status === 200 && decodeURI(response.url).includes("🀄️wfc/") && /[.]wasm(?:[?]|$)/u.test(response.url)), "the browser loaded WFC WebAssembly");
      assert.deepEqual(errors, [], "the hosted solve completed without browser errors");
      console.log(locale + " WFC 3D solve reached " + collapsed + " and " + observations.finalized);
    } catch (error) {
      failures++;
      console.error(locale, String(error));
    } finally {
      const text = await page.locator("body").innerText({ timeout: 3000 }).catch(() => "");
      await writeFile(new URL(locale + ".json", output), JSON.stringify({ text, errors, messages, resources, streamFrames, observations }, null, 2));
      await page.screenshot({ path: fileURLToPath(new URL(locale + ".png", output)), timeout: 8000 }).catch(() => {});
      await context.close();
    }
  }
} finally {
  await browser.close();
}
process.exitCode = failures > 0 ? 1 : 0;
