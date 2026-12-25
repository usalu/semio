/** ⬆️ A visitor's drawing over an update of the published site: a wall drawn on the first deployment is still there on the second, or, where its stored file cannot be read there, the visitor keeps and downloads that file and goes on, with no failed request and no console error
 * after the first reload. The first folder may predate `release.json`. usage from the repository root: bun upgrade.mjs <first deploy folder> <second deploy folder> <work folder> [en,de]; exit 1 names every failed check. */
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [first, second, work] = process.argv.slice(2, 5).map((path) => resolve(path)), languages = (process.argv[5] ?? "en,de").split(",");
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
mkdirSync(work, { recursive: true });
const link = join(work, "current"), log = join(work, "requests.jsonl"), port = 6363, url = `http://127.0.0.1:${port}/`;
const point = (to) => { rmSync(link, { force: true }); symlinkSync(to, link); };
let failures = 0;
for (const language of languages) {
  const check = (name, holds, detail = "") => { if (!holds) failures += 1; console.log(`${language} ${holds ? "ok" : "FAILED"} ${name}${detail ? ` ${detail}` : ""}`); };
  const profile = join(work, `profile-${language}`), errors = [], refused = [];
  rmSync(profile, { recursive: true, force: true }); writeFileSync(log, ""); point(first);
  const server = spawn(process.execPath, [join(import.meta.dir, "pages-server.mjs"), link, String(port), log, "0", "0"], { stdio: "ignore" });
  await Bun.sleep(1000);
  const context = await chromium.launchPersistentContext(profile, { channel: "chrome", viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", args: ["--enable-gpu", "--use-angle=metal"] });
  try {
    const page = context.pages()[0] ?? (await context.newPage()); page.setDefaultTimeout(15000);
    page.on("pageerror", (error) => errors.push(String(error).slice(0, 1200)));
    page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 1200)));
    context.on("response", (reply) => reply.status() >= 400 && refused.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname).slice(-70)}`));
    const driver = createDriver(page, url, work, language), walls = async () => (await driver.counts()).wall ?? 0;
    const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180000 }); await page.waitForTimeout(8000); await driver.show("plan"); };
    const wall = async (from) => { await driver.idle(); await driver.makeRoom(); await driver.arm("w"); await driver.enter(from); await driver.enter("4<0"); await page.keyboard.press("Escape"); await driver.idle(); await page.waitForTimeout(4000); };
    await page.goto(url); await ready();
    const start = await walls(); await wall("0, -3"); const drawn = await walls();
    check("wall on the first deployment", drawn === start + 1, `${start} to ${drawn}`);
    const kept = () => page.evaluate(async () => { const db = await new Promise((done) => { const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result); }); const store = db.transaction("documents").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll(); const rows = await new Promise((done) => { values.onsuccess = () => done(keys.result.map((key, index) => [String(key).slice(0, 110), values.result[index].bytes.byteLength])); }); db.close(); return JSON.stringify(rows); });
    console.log(`${language} documents of the first deployment ${await kept()}`);
    point(second); errors.length = refused.length = 0;
    await page.goto("about:blank"); await page.goto(url); await page.waitForTimeout(15000);
    console.log(`${language} return before a reload: ${refused.length} refused, ${errors.length} errors ${JSON.stringify([...new Set([...refused, ...errors])].slice(0, 3))}`);
    errors.length = refused.length = 0;
    await page.reload(); await ready();
    const trees = JSON.parse(readFileSync(join(second, "release.json"), "utf8")).trees, loaded = await page.evaluate(() => performance.getEntriesByType("resource").map((entry) => decodeURIComponent(entry.name)));
    check("the page is the second deployment", loaded.some((source) => trees.some((tree) => source.includes(tree))));
    const notice = page.locator("[data-semio-unloaded-documents]"), blocked = await notice.first().isVisible().catch(() => false);
    if (blocked) {
      const old = JSON.parse(await kept());
      await page.screenshot({ path: join(work, `notice-${language}.png`) });
      const waiting = page.waitForEvent("download", { timeout: 15000 }).catch(() => null);
      await page.locator('[data-semio-unloaded-action="keep"]').first().click(); await page.waitForTimeout(6000);
      const state = await page.locator("[data-semio-unloaded-state]").first().getAttribute("data-semio-unloaded-state").catch(() => null);
      check("the stored file is kept and work goes on", state === "kept", String(state));
      await page.screenshot({ path: join(work, `kept-${language}.png`) });
      const button = page.locator('[data-semio-unloaded-action="download-kept"]').first(); let bytes = 0;
      if (await button.isVisible().catch(() => false)) { await button.click(); const file = await waiting; if (file) bytes = readFileSync(await file.path()).byteLength; }
      check("the kept file downloads unchanged in size", old.some((row) => row[1] === bytes), `${bytes} of ${JSON.stringify(old.map((row) => row[1]))}`);
      errors.length = 0;
    } else check("the drawing survives the update", (await walls()) === drawn, `${await walls()} of ${drawn}`);
    const base = await walls();
    console.log(`${language} documents after the update ${await kept()}`);
    await wall("0, -5"); check("drawing goes on", (await walls()) === base + 1, `${base} to ${await walls()}`);
    await page.reload(); await ready(); check("and is kept over a reload", (await walls()) === base + 1, `${await walls()}`); check("no notice after the reload", !(await notice.first().isVisible().catch(() => false)));
    check("no refused request", refused.length === 0, refused.slice(0, 3).join(" ")); check("no error", errors.length === 0, JSON.stringify([...new Set(errors)].slice(0, 4)));
    console.log(`${language} documents at the end ${await kept()}`);
    await page.screenshot({ path: join(work, `upgrade-${language}.png`) });
  } catch (error) { check("run", false, String(error.message).split("\n")[0].slice(0, 220)); }
  await context.close(); server.kill(); rmSync(profile, { recursive: true, force: true }); unlinkSync(link);
}
process.exit(failures ? 1 : 0);
