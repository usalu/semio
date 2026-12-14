/** 🧯 Switches the editor to the Viewer role and back and prints every console line around an `ordered-map root must be explicitly retired` panic, with the full message the matrix row truncates. Usage: node viewer-panic-probe.mjs [2d|3d] */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const app = APPS[process.argv[2] ?? "2d"];
const browser = await chromium.launch();
const lines = [];
const x = new Ctx(app, browser, { shots: fileURLToPath(new URL("../🗑️generated/viewer-panic/", import.meta.url)) });
await x.init();
x.page.on("console", m => lines.push(m.text()));
x.page.on("pageerror", e => lines.push("PAGEERROR " + e.message));
await x.boot();
await x.btn("Viewer").first().click();
await x.page.waitForTimeout(4000);
await x.btn("Editor").first().click();
await x.page.waitForTimeout(4000);
const at = lines.findIndex(l => l.includes("panicked at"));
console.log(at < 0 ? "NO PANIC" : lines.slice(Math.max(0, at - 3), at + 25).join("\n---\n"));
await browser.close();
