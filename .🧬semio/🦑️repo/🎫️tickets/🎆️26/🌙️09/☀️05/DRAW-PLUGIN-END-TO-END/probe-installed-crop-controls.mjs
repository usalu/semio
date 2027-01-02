import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { readFile } from "node:fs/promises";

const [root, origin] = process.argv.slice(2);
const url = name => pathToFileURL(resolve(root, name));
const { chromium } = createRequire(url("🧭️journeys.mjs"))("playwright");
const { cropFixturePngV1, cropFrameV1, cropPointerV1, cropLeftSampleV1 } = await import(url("✂️crop-pixels.mjs"));
const { canvasPixelsV1 } = await import(url("📷️canvas-picture.mjs"));
const { openCommandForm } = await import(url("🎛️commands.mjs"));
const fixture = JSON.parse(await readFile(url("✂️crop-pixels.json"), "utf8"));
const { exportCommand } = JSON.parse(await readFile(url("🔣️.json"), "utf8"));
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  page.on("pageerror", error => console.log("pageerror", error.message));
  page.on("console", event => { if (["error", "warning"].includes(event.type())) console.log(event.type(), event.text()); });
  await page.addInitScript(() => {
    window.cropEventProbe = [];
    for (const kind of ["click", "pointerdown", "keyup"]) addEventListener(kind, event => {
      const row = event.target instanceof Element ? event.target.closest('[id$="drawing-inspector.canvasCrop"]') : null;
      if (row || event instanceof KeyboardEvent && ["v", "Enter", "Escape"].includes(event.key)) {
        window.cropEventProbe.push({ kind, key: event.key, target: event.target.outerHTML.slice(0, 500), row: row?.id });
      }
    }, true);
  });
  await page.goto(new URL("?plugin=draw&lang=en", origin).href, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, { timeout: 90000 });
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
  const surface = page.locator('[data-surface-role="editor"] [data-drawing-surface]').first();
  await canvas.waitFor({ timeout: 30000 });
  const form = await openCommandForm(page, { ...exportCommand, category: "document", command: "addLayer" });
  await form.arg("kind").click();
  await page.getByRole("option", { name: "Image", exact: true }).click();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), form.execute.click()]);
  await chooser.setFiles({ name: "crop-fixture.png", mimeType: "image/png", buffer: await cropFixturePngV1(fixture) });
  const panel = id => page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.' + id + '"]').first();
  const openPanel = async id => { if (!await panel(id).isVisible()) await page.locator('button[id="framework.panel.' + id + '"]').first().click(); return panel(id); };
  const layer = (await openPanel("artifact")).getByText(/^crop-fixture(?:\.png)?$/).first();
  await layer.click({ timeout: 30000 });
  const key = async name => { await surface.focus(); await page.keyboard.press(name); };
  await key("v");
  await key("Shift+1");
  const crop = (await openPanel("inspection")).locator('[id$="drawing-inspector.canvasCrop"]').first();
  await crop.waitFor({ timeout: 15000 });
  const markup = await crop.evaluate(row => ({ row: row.outerHTML, parent: row.parentElement.outerHTML.slice(0, 1200) }));
  console.log("crop markup", JSON.stringify(markup));
  let point, frame;
  for (let attempt = 0; attempt < 50; attempt++) {
    try {
      frame = await cropFrameV1(await canvasPixelsV1(canvas), fixture);
      assert(frame.right - frame.left > 192);
      point = cropPointerV1(frame, await canvas.boundingBox());
      break;
    } catch { await delay(150); }
  }
  assert(point);
  const probe = async label => {
    const scan = [];
    for (const x of [-16, -8, -4, 0, 4, 8, 16]) {
      await page.mouse.move(point.x+x, point.y);
      scan.push(await surface.evaluate(node => ({ computed: getComputedStyle(node).cursor, inline: node.style.cursor })));
    }
    const info = await page.evaluate(() => ({
      presses: [...document.querySelectorAll('button[aria-pressed=true]')].map(button => [button.id,button.getAttribute('aria-label')]),
      canvas: [...document.querySelector('[data-surface-role="editor"] [data-drawing-surface]').attributes].map(x => [x.name, x.value]).filter(([k]) => k !== "style"),
      events: window.cropEventProbe.splice(0),
    }));
    console.log(label, JSON.stringify({ cursor: scan.map(value => value.inline || value.computed.split(", ").at(-1)), info, point }));
  };
  const attemptDrag = async label => {
    await page.mouse.move(point.x, point.y);
    const target = await page.evaluate(({ x, y }) => {
      const hit = document.elementFromPoint(x, y);
      return [hit?.tagName, hit?.closest("[data-drawing-surface]")?.getAttribute("data-surface-id")];
    }, point);
    const before = await cropLeftSampleV1(await canvasPixelsV1(canvas), frame, fixture);
    await page.mouse.down();
    let during, after;
    try {
      await page.mouse.move(point.x + point.delta, point.y, { steps: 12 });
      await delay(400);
      during = await cropLeftSampleV1(await canvasPixelsV1(canvas), frame, fixture);
    } finally { await page.mouse.up(); }
    after = await cropLeftSampleV1(await canvasPixelsV1(canvas), frame, fixture);
    console.log("gesture", JSON.stringify({ label, before, during, after, target }));
  };
  await probe("before");
  await crop.getByRole("button", { name: "Crop on Canvas", exact: true }).click();
  await delay(300);
  await probe("after accessible crop button");
  await attemptDrag("inspector");
  await key("Escape");
  await layer.click({ timeout: 30000 });
  await key("v");
  await key("Enter");
  await delay(300);
  await probe("after canvas Enter with selected layer");
  await attemptDrag("canvas Enter");
} finally { await browser.close(); }
