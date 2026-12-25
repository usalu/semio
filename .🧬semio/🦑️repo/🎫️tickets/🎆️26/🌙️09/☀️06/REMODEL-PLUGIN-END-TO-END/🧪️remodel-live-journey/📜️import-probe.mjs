/** 🔎️ Imports the 36 orbit frames, touches nothing for 90 s and samples the page every 2 s; then toggles Media, reads Tasks and History and runs a reconstruction.
 * Keeps every console line, worker lines included. Usage: bun <this file> [--out <dir>] [--seconds 90] [--every 2] [--no-screenshots] [--import-only] [--first <seconds without any read>] [--diagnostics] [--component <📸️remodel module folder served instead of the published one>] */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { ensureServer, openSession, orbitFrames } from "./📜️journey.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const option = (name, fallback) => (process.argv.includes(`--${name}`) ? process.argv[process.argv.indexOf(`--${name}`) + 1] : fallback);
const out = resolve(option("out", join(here, "..", "🗑️generated", "live-journey", "import-probe")));
const seconds = Number(option("seconds", "90")), every = Number(option("every", "2"));
const shots = !process.argv.includes("--no-screenshots"), importOnly = process.argv.includes("--import-only");
mkdirSync(out, { recursive: true });
const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
const stopServer = await ensureServer();
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
const component = option("component", undefined);
const session = await openSession(browser, { component });
const { page } = session;
const log = [];
page.on("console", message => log.push(`${session.now().toFixed(1)} ${message.type()} ${message.text()}`));
page.on("worker", worker => log.push(`${session.now().toFixed(1)} worker ${decodeURIComponent(worker.url())}`));
if (process.argv.includes("--diagnostics")) {
  await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  await page.reload();
  await page.waitForTimeout(8000);
}
let previous = "";
const sample = async label => {
  const text = await session.text();
  const bars = await page.locator("progress").count();
  const counted = [...text.matchAll(/(\d+) (?:photos|Fotos)/g)].map(match => match[0]).join(",");
  const line = `${session.now().toFixed(1)} ${label} progress=${bars} count=[${counted}]`;
  console.log(text === previous ? `${line} unchanged` : `${line}\n    ${text.slice(0, 900)}`);
  previous = text;
  if (shots) await page.screenshot({ path: join(out, `${label}.png`) });
};
try {
  await session.show("remodeling.media");
  await sample("before");
  await session.importFiles("Import photos", orbitFrames);
  await page.waitForTimeout(Number(option("first", "0")) * 1000);
  const started = Date.now();
  for (let turn = 0; Date.now() - started < seconds * 1000; turn++) {
    await page.waitForTimeout(every * 1000);
    await sample(`quiet-${String(turn).padStart(2, "0")}`);
  }
  if (importOnly) throw new Error("import only");
  for (const label of ["media-closed", "media-reopened"]) {
    await session.panel("remodeling.media").first().click();
    await page.waitForTimeout(2000);
    await sample(label);
  }
  for (const [label, id] of [["tasks", "os.task-manager"], ["history", "framework.panel.history"], ["run", "remodeling.run"]]) {
    await session.panel(id).first().click();
    await page.waitForTimeout(3000);
    await sample(label);
  }
  await page.locator('[id$="framework.toolRun.ready.toolRunStart"]').first().click({ timeout: 30000 });
  for (let turn = 0; turn < 12; turn++) {
    await page.waitForTimeout(5000);
    await sample(`running-${String(turn).padStart(2, "0")}`);
  }
} catch (error) {
  console.log(`stopped: ${String(error.message).slice(0, 600)}`);
}
writeFileSync(join(out, "console.log"), log.join("\n"));
await browser.close().catch(() => {});
if (!process.argv.includes("--keep-server")) stopServer();
