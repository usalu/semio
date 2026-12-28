/** 🧭️ Lists the files a first start really asks for: serves a finished distribution, opens it once per language without a service worker and records every request until the editor surface shows. */
import { spawn } from "node:child_process";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [folder, output] = process.argv.slice(2).map(path => resolve(path));
if (!folder || !output) throw Error("usage: trace-start.mjs <distribution> <start-files.json>");
const here = fileURLToPath(new URL(".", import.meta.url));
const repository = resolve(here, "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
const serve = resolve(here, "../../../../🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🚢️static-site/serve.mjs");
const log = `${output}.log`, port = `${output}.port`;
for (const file of [log, port, output]) rmSync(file, { force: true });
const server = spawn("node", [serve, folder, port], { env: { ...process.env, SERVE_LOG: log }, stdio: "inherit" });
const browser = await chromium.launch();
try {
  for (let attempt = 0; attempt < 100 && !existsSync(port); attempt++) await delay(100);
  const origin = `http://127.0.0.1:${readFileSync(port, "utf8").split(" ")[0]}/`;
  for (const locale of ["en-GB", "de-DE"]) {
    const page = await browser.newPage({ locale, viewport: { width: 1440, height: 900 } });
    await page.goto(origin);
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 120000 });
    await page.waitForTimeout(3000);
    await page.close();
  }
  const files = [...new Set(readFileSync(log, "utf8").split("\n").filter(line => line.startsWith("200\t")).map(line => line.split("\t")[2].slice(1) || "index.html"))].sort();
  writeFileSync(output, `${JSON.stringify(files, null, 2)}\n`);
  console.log(`[trace] a first start asks for ${files.length} files`);
} finally {
  await browser.close();
  server.kill();
  for (const file of [log, port]) rmSync(file, { force: true });
}
