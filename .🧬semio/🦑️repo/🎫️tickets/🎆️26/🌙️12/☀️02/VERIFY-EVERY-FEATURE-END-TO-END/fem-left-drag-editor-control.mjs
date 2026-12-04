import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["3d"], url: "http://127.0.0.1:6249/?plugin=fem3d&role=editor" };
const out = fileURLToPath(new URL("./🗑️generated/fem-left-drag-editor-control" + (process.argv.includes("--verify") ? "-verified" : "") + "/", import.meta.url));
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const samples = [];
const pressed = () => context.page.locator('button[aria-pressed="true"]').evaluateAll(buttons => buttons.map(button => ({
  id: button.id, text: button.innerText.trim(), label: button.getAttribute("aria-label"),
})));
const camera = () => context.modelPanel().locator(".semio-world-3d-host").first().evaluate(element =>
  [...element.attributes].filter(attribute => /camera|interaction|utility/.test(attribute.name)).map(attribute => [attribute.name, attribute.value]));
async function measure(label) {
  const prior = await camera();
  const armed = await pressed();
  const before = await context.stable();
  const bounds = await context.modelPanel().locator(".semio-world-3d-host canvas").first().boundingBox();
  const x = Math.round(bounds.x + bounds.width * 0.72);
  const y = Math.round(bounds.y + bounds.height * 0.77);
  await context.drag(x, y, x + 70, y + 49, { n: 10, dt: 120 });
  const changedAt = await context.changed(before, null, 7000);
  samples.push({ label, armed, prior, after: await camera(), changedAt, selection: await context.selection() });
}
try {
  await context.init();
  await context.boot(180000);
  await context.toSummary();
  await context.utilsOpen();
  await measure("initial utility");
  const selection = context.page.getByRole("button", { name: /^(Select|Marquee Select|Lasso Select|Direct Select)$/, pressed: true }).first();
  if (await selection.isVisible()) {
    await selection.click();
    await context.page.waitForTimeout(1700);
    await measure("selection button toggled");
  } else {
    await context.page.keyboard.press("Escape");
    await context.page.waitForTimeout(1700);
    await measure("escape");
  }
  await context.util("Transform");
  await measure("transform armed");
  if (process.argv.includes("--verify")) {
    for (const { label, prior, after } of samples) {
      const position = attributes => JSON.parse(new Map(attributes).get("data-viewport-camera-json")).position;
      assert.notDeepEqual(position(prior), position(after), label + " must move the viewport camera");
    }
  }
  console.log(JSON.stringify(samples.map(({ label, armed, changedAt }) => ({ label, armed, changedAt }))));
} finally {
  await mkdir(out, { recursive: true });
  await writeFile(out + "/evidence.json", JSON.stringify(samples, null, 2));
  await browser.close();
}
