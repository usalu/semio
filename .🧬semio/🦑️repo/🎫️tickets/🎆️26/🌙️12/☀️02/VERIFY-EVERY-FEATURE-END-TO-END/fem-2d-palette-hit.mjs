import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { fileURLToPath } from "node:url";

const verify = process.argv.includes("--verify-disabled");
const out = fileURLToPath(new URL("./🗑️generated/fem-2d-palette-hit" + (verify ? "-aria" : "") + "/", import.meta.url));
const browser = await chromium.launch();
const context = new Ctx({ ...APPS["2d"], url: "http://127.0.0.1:6248/?plugin=fem2d&role=editor" }, browser, { out, shots: out });
const samples = [];
async function snapshot(label) {
  const panel = context.windowPanel("model");
  const controls = panel.getByRole("button", { name: /^(Clear Selection|Select All|Translate Selection)/ });
  const targets = await controls.evaluateAll(items => items.map(button => {
    const rect = button.getBoundingClientRect();
    const describe = node => node ? { id: node.id, role: node.getAttribute("role"), html: node.tagName, slot: node.getAttribute("data-slot"), pointer: getComputedStyle(node).pointerEvents, aria: node.getAttribute("aria-disabled") ?? node.closest('[role="treeitem"]')?.getAttribute("aria-disabled"), disabled: node.disabled } : null;
    const top = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
    return { label: button.innerText, rect: [rect.x, rect.y, rect.width, rect.height], button: describe(button), top: describe(top), belongs: button.contains(top), owners: [describe(button.parentElement), describe(button.parentElement?.parentElement)], focus: describe(document.activeElement) };
  }));
  samples.push({ label, targets, selection: await context.selection(), palette: await context.paletteOpen() });
}
try {
  await context.init();
  await context.boot(180000);
  await context.workbench();
  await context.selectRow(/^ridge\b/, { group: "Nodes" });
  await context.openPalette();
  await snapshot("selected from artifact tree");
  await context.page.waitForTimeout(1000);
  await snapshot("settled palette");
  if (verify) {
    const buttons = samples.at(-1).targets;
    if (buttons.length !== 3 || buttons.some(entry => entry.button.aria !== "true")) throw new Error("Locked palette actions must expose aria-disabled");
  }
  try { await context.windowPanel("model").getByRole("button", { name: "Clear Selection", exact: true }).click({ trial: true, timeout: 5000 }); samples.push({ trial: "hit succeeded" }); }
  catch (error) { samples.push({ trial: String(error).slice(-2000) }); }
  await snapshot("after trial");
  console.log(JSON.stringify(samples));
} finally {
  await mkdir(out, { recursive: true });
  await writeFile(out + "/evidence.json", JSON.stringify(samples, null, 2));
  await browser.close();
}

