/** 🔎️ Reproduces the shell findings on a running BIM editor. usage: bun probe.ts <step> <screenshot directory> [url] (run from the repository root) */
import { join } from "node:path";
import { launchEditorPage } from "../bim-editor-driver.ts";

const [step = "boot", out = "/tmp", url = "http://127.0.0.1:6320"] = process.argv.slice(2);
const { browser, page, errors } = await launchEditorPage("en");
const shot = (name: string) => page.screenshot({ path: join(out, `${name}.png`) });
const log = (...parts: unknown[]) => console.log(...parts.map((part) => (typeof part === "string" ? part : JSON.stringify(part))));
page.on("console", (message: any) => { if (/refused|error|unreadable/i.test(message.text())) log("console", message.type(), message.text().slice(0, 300)); });
await page.goto(`${url}/?example=house`, { waitUntil: "domcontentloaded", timeout: 180000 });
await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 400000 });
await page.waitForTimeout(4000);
const steps = await import("./steps.ts");
try {
  await (steps as any)[step]({ page, shot, log });
} finally {
  for (const error of errors.slice(0, 8)) log("pageerror", error.slice(0, 300));
  await browser.close();
}
