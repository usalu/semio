import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ UI probe: boots, opens the Artifact panel and the command palette, types a command and records what the page offers (roles, names, screenshots) into `🗑️generated/journey/probe-ui.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
report.timings = (await import("./journey-kit.ts")).timings;
report.buttons = await page.getByRole("button").evaluateAll(nodes => nodes.map(node => (node.getAttribute("aria-label") ?? node.textContent ?? "").trim()).filter(Boolean).slice(0, 80));
await page.screenshot({ path: join(out, "probe-ui-0.png") });
const first = c.treeItems().first(); await first.click(); await page.waitForTimeout(800);
report.afterSelect = { status: await c.statusText(), step: await c.stepText(), tree: await c.treeItems().evaluateAll(nodes => nodes.slice(0, 3).map(node => node.outerHTML.slice(0, 400))) };
await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p"); await page.waitForTimeout(1000);
report.dialogs = await page.getByRole("dialog").evaluateAll(nodes => nodes.map(node => node.outerHTML.slice(0, 600)));
await page.screenshot({ path: join(out, "probe-ui-1.png") });
await page.keyboard.type("Add Object"); await page.waitForTimeout(800);
report.options = await page.getByRole("option").allInnerTexts();
await page.screenshot({ path: join(out, "probe-ui-2.png") });
await page.keyboard.press("Escape");
report.faults = s.faults;
await writeFile(join(out, "probe-ui.json"), JSON.stringify(report, null, 2));
await browser.close();
console.log("probe-ui done");
