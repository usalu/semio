/**
 * 🔬️ Narrows down the import trap: imports the 36 orbit frames (or not) in a fresh page and drives one panel rhythm until a trap or the end.
 *
 * Usage: bun <this file> --variant quiet|none|<panel id> [--pause 700] [--rounds 3] [--no-import] [--video] [--diagnostics] [--out <dir>]
 */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { ensureServer, openSession, orbitFrames, panelTabs, recordVideo } from "./📜️journey.mjs";
const here = dirname(fileURLToPath(import.meta.url));
const option = (name, fallback) => (process.argv.includes(`--${name}`) ? process.argv[process.argv.indexOf(`--${name}`) + 1] : fallback);
const variant = option("variant", "quiet"), pause = Number(option("pause", "700")), rounds = Number(option("rounds", "3")), repeats = Number(option("repeats", "3"));
const imports = !process.argv.includes("--no-import"), diagnostics = process.argv.includes("--diagnostics"), video = process.argv.includes("--video");
const out = resolve(option("out", join(here, "..", "🗑️generated", "live-journey", "import-trap")));
mkdirSync(out, { recursive: true });
const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
const stopServer = await ensureServer();
for (let repeat = 1; repeat <= repeats; repeat++) {
  const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
  const session = await openSession(browser);
  const log = [], started = Date.now();
  session.page.on("console", message => log.push(`${((Date.now() - started) / 1000).toFixed(1)} ${message.type()} ${message.text()}`));
  let at = "start", trap = "";
  const check = async where => {
    at = where;
    await session.healthy();
  };
  try {
    if (diagnostics) {
      await session.page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
      await session.page.reload();
      await session.page.waitForTimeout(8000);
    }
    if (imports) {
      const recorded = video ? await recordVideo(session) : null;
      await session.show("remodeling.media");
      log.push(`${((Date.now() - started) / 1000).toFixed(1)} mark import starts`);
      await session.importFiles(video ? "Import video" : "Import photos", video ? [recorded] : orbitFrames);
      await session.idle({ timeout: 300, until: text => !/No (media streams|photos or video) imported yet/.test(text) });
    }
    await check(imports ? "after import" : "boot");
    const list = variant === "quiet" ? [] : variant === "all" ? panelTabs : [variant];
    for (let round = 1; round <= rounds; round++)
      for (const id of list) {
        await session.panel(id).click({ timeout: 15000 });
        await session.page.waitForTimeout(pause);
        await check(`round ${round} opened ${id}`);
        await session.panel(id).click({ timeout: 15000 });
        await session.page.waitForTimeout(pause);
        await check(`round ${round} closed ${id}`);
      }
    await session.page.waitForTimeout(40000);
    await check("after 40 s quiet");
  } catch (error) {
    trap = session.console.find(row => /original-turn|trapped/.test(row.text))?.text.slice(0, 200) ?? String(error.message).slice(0, 200);
  }
  const name = `${variant}-${video ? "video" : imports ? "import" : "noimport"}-${pause}-${repeat}`;
  writeFileSync(join(out, `${name}.log`), log.join("\n"));
  console.log(`${trap ? "TRAP" : "ok"} ${name} ${((Date.now() - started) / 1000).toFixed(0)} s, last ${at}${trap ? ` — ${trap}` : ""}`);
  await browser.close().catch(() => {});
}
stopServer();
