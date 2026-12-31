/** ⬆️ A visitor's drawing over an update of the published site: a wall drawn on the first deployment is still there on the second, or, where its stored file cannot be read there, the visitor keeps and downloads that file and goes on, with no failed request and no console error
 * after the first reload. The old folder must match the selected pinned tree cohort. usage from the repository root: bun upgrade.mjs <first deploy folder> <second deploy folder> <work folder> [en,de]; exit 1 names every failed check. */
import { spawn } from "node:child_process";
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, readSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { editedDocuments, matchesEditedDocument } from "./retained.mjs";
import { appendUpgradeResultV1, sameUpgradeWallsV1 } from "./upgrade-wall.mjs";
import { selectOwnedAssetV1, oldAssetCacheKeyV1 } from "./upgrade-owned.mjs";
import { oldRootPinsV1 } from "./upgrade-custody.mjs";
import { createDriver } from "../bim-editor-driver.ts";
import { browserRuntime } from "./lib-1229.mjs";
import { candidateResourceLoadedV1, readUpgradeReleaseV1 } from "./upgrade-release.mjs";

/** 🟢 Starts the union host and trusts only readiness from its own IPC channel. */
export async function startUpgradeHostV1(script, args, { timeout = 300000, env = process.env } = {}) {
 const child = spawn(process.execPath, [script, ...args], { env, stdio: ["ignore", "pipe", "pipe", "ipc"] });
 const ended = new Promise(resolve => child.once("close", resolve));
 child.stdout.on("data", chunk => process.stdout.write(chunk));
 child.stderr.on("data", chunk => process.stderr.write(chunk));
 child.on("error", error => process.stderr.write(String(error) + "\n"));
 const host = { child, ended };
 try {
  const port = await new Promise((resolve, reject) => {
   const timer = setTimeout(() => reject(new Error("union host startup timed out")), timeout);
   const finish = fn => value => { clearTimeout(timer); child.off("message", message); child.off("error", failed); child.off("close", closed); fn(value); };
   const ready = finish(resolve), failed = finish(reject), closed = finish(code => reject(new Error("union host exited " + code)));
   const message = value => {
    if (!value || value.schema !== "semio.pages-host-ready/v1" || value.pid !== child.pid || value.root !== args[0] || value.host !== "127.0.0.1" || !Number.isInteger(value.port) || value.port < 1 || value.port > 65535) return failed(new Error("Invalid union host readiness"));
    ready(value.port);
   };
   child.on("message", message); child.once("error", failed); child.once("close", closed);
  });
  return { ...host, url: `http://127.0.0.1:${port}/` };
 } catch (error) {
  await stopUpgradeHostV1(host);
  throw error;
 }
}

/** 🛑 Stops the exact owned host and waits for its process to close. */
export async function stopUpgradeHostV1(host) {
 if (host.child.pid && host.child.exitCode === null && host.child.signalCode === null) host.child.kill();
 await host.ended;
}

async function main() {
const [first, second, work] = process.argv.slice(2, 5).map((path) => resolve(path)), languages = (process.argv[5] ?? "en,de").split(",");
const baselinePath = resolve(process.env.SEMIO_OLD_BASELINE ?? join(import.meta.dir, "..", "🗑️generated", "pages-resume-baseline-1229.json"));
const cohort = process.env.SEMIO_OLD_COHORT ?? "committed";
if (!["committed", "current"].includes(cohort)) throw new Error("Invalid union cohort");
const baselinePin = process.env.SEMIO_OLD_BASELINE_SHA256 ?? "f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a";
const baselineBytes = readFileSync(baselinePath);
if (createHash("sha256").update(baselineBytes).digest("hex") !== baselinePin) throw new Error("Union baseline digest changed");
const baseline = JSON.parse(baselineBytes.toString("utf8"));
const strict = process.env.SEMIO_UPGRADE_STRICT === "1", resultPath = process.env.SEMIO_UPGRADE_COHORT_RESULT;
if (strict && (!resultPath || !/^[a-f0-9]{64}$/u.test(process.env.SEMIO_CANDIDATE_RECEIPT_SHA256 ?? "") || languages.join(",") !== "en,de")) throw Error("Strict upgrade requires a result path, candidate pin and both languages");
const rootPins = strict ? await oldRootPinsV1(baseline, cohort) : null;
const results = [];
const { chromium, browserLaunchOptionsV1 } = await browserRuntime();
mkdirSync(work, { recursive: true });
const link = join(work, "current"), log = join(work, "requests.jsonl");
const point = (to) => { rmSync(link, { force: true }); symlinkSync(to, link); };
let failures = 0;
for (const language of languages) {
  const checks = [];
  const check = (name, holds, detail = "") => { checks.push({ name, pass: Boolean(holds) }); if (!holds) failures += 1; console.log(`${language} ${holds ? "ok" : "FAILED"} ${name}${detail ? ` ${detail}` : ""}`); };
  const profile = join(work, `p-${language}`), errors = [], refused = [];
  rmSync(profile, { recursive: true, force: true }); writeFileSync(log, "");
  let context, ownedAsset, host;
  try {
    point(first);
    host = await startUpgradeHostV1(join(import.meta.dir, "pages-server.mjs"), [link, "0", log, "0", "0", "600", first, second, baselinePath, baselinePin, cohort, ...(process.env.SEMIO_CANDIDATE_RECEIPT_SHA256 ? [process.env.SEMIO_CANDIDATE_RECEIPT_SHA256] : [])]);
    const url = host.url;
    context = await chromium.launchPersistentContext(profile, { ...browserLaunchOptionsV1(), channel: "chromium", viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB" });
    const page = context.pages()[0] ?? (await context.newPage()); page.setDefaultTimeout(15000);
    page.on("pageerror", (error) => errors.push(String(error).slice(0, 1200)));
    page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 1200)));
    context.on("response", (reply) => reply.status() >= 400 && refused.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname).slice(-70)}`));
    const driver = createDriver(page, url, work, language), walls = async () => (await driver.counts()).wall ?? 0;
    const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180000 }); await page.waitForTimeout(8000); await driver.show("plan"); };
    const wall = async (from) => { await driver.idle(); await driver.makeRoom(); await driver.arm("w"); await driver.enter(from); await driver.enter("4<0"); await page.keyboard.press("Escape"); await driver.idle(); await page.waitForTimeout(4000); };
    await page.goto(url); await ready();
    let oldAsset;
    if (existsSync(join(first, "release.json"))) {
      const previousBytes = readFileSync(join(first, "release.json"));
      if (strict && createHash("sha256").update(previousBytes).digest("hex") !== rootPins.get("release.json").sha256) throw Error("Old release changed");
      const previous = JSON.parse(previousBytes.toString("utf8"));
      const known = new Map(baseline.files.map(entry => ["/" + entry.path, entry]));
      const choices = Object.entries(previous.large ?? {}).filter(([path, hash]) => known.get(path)?.sha256.slice(0, hash.length) === hash && typeof hash === "string" && /^(?:[a-f0-9]{16}|[a-f0-9]{64})$/u.test(hash) && previous.trees?.some(tree => path.startsWith(tree)) && !path.split("/").slice(1).some(part => !part || part === "." || part === ".." || part.includes("\\"))).map(([path, hash]) => { const name = join(first, path.slice(1)); try { return { path, hash, size: statSync(name).size, name }; } catch { return null; } }).filter(item => item && item.size >= 16).sort((a, b) => a.size - b.size);
      if (!choices.length) throw new Error("previous release has no testable large asset");
      oldAsset = choices[0];
      if (process.env.SEMIO_CANDIDATE_RECEIPT_SHA256) {
        const owned = selectOwnedAssetV1(previous, baseline, baseline[cohort === "committed" ? "committedTrees" : "currentTrees"], path => readFileSync(join(first, path)));
        ownedAsset = owned;
        oldAsset = { path: owned.path, hash: oldAssetCacheKeyV1(previous, owned), size: owned.bytes, name: join(first, owned.path.slice(1)) };
      }
      oldAsset.expected = Buffer.alloc(16);
      const fd = openSync(oldAsset.name, "r"); try { if (readSync(fd, oldAsset.expected, 0, 16, 0) !== 16) throw new Error("could not read previous asset"); } finally { closeSync(fd); }
      await page.waitForFunction(() => navigator.serviceWorker.controller !== null, undefined, { timeout: 60000 });
      const primed = await page.evaluate(async ({ path, hash }) => {
        const reply = await fetch(path); if (reply.status !== 200 || !reply.body) return false;
        const reader = reply.body.getReader(); while (!(await reader.read()).done) {}
        const cache = await caches.open("semio-site-release"), deadline = Date.now() + 30000;
        while (Date.now() < deadline) { if (await cache.match("/semio-release/" + hash)) return true; await new Promise(resolve => setTimeout(resolve, 100)); }
        return false;
      }, { path: oldAsset.path, hash: oldAsset.hash });
      check("previous release asset cached", primed, oldAsset.path);
    } else if (process.env.SEMIO_CANDIDATE_RECEIPT_SHA256) throw Error("Pinned upgrade requires an old asset receipt");
    else console.log(language + " previous release has no asset receipt; range continuity not exercised");
    const documents = () => page.evaluate(async () => { const db = await new Promise((done, reject) => { const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result); open.onerror = () => reject(open.error); }); const store = db.transaction("documents").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll(); const rows = await new Promise((done, reject) => { values.onsuccess = () => done(keys.result.map((key, index) => { const bytes = values.result[index].bytes; return [String(key), Array.from(bytes instanceof ArrayBuffer ? new Uint8Array(bytes) : new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength))]; })); values.onerror = () => reject(values.error); }); db.close(); return rows; });
    const before = await documents();
    const start = await walls(); await wall("0, -3"); const drawn = await walls();
    const edited = editedDocuments(before, await documents());
    check("the drawing changes a stored document", edited.length > 0, `${edited.length} changed`);
    check("wall on the first deployment", drawn === start + 1, `${start} to ${drawn}`);
    const nativeModel = async (name) => JSON.parse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    const oldModel = await nativeModel("upgrade-before-" + language + ".json").catch(() => null);
    const kept = async () => JSON.stringify((await documents()).map(([key, bytes]) => [key.slice(0, 110), bytes.length]));
    console.log(`${language} documents of the first deployment ${await kept()}`);
    point(second); errors.length = refused.length = 0;
    await page.goto("about:blank"); await page.goto(url); await page.waitForTimeout(15000);
    console.log(`${language} return before a reload: ${refused.length} refused, ${errors.length} errors ${JSON.stringify([...new Set([...refused, ...errors])].slice(0, 3))}`);
    errors.length = refused.length = 0;
    await page.reload(); await ready();
    const trees = (await readUpgradeReleaseV1({ candidate: second, origin: url, pin: process.env.SEMIO_CANDIDATE_RECEIPT_SHA256 })).trees, loaded = await page.evaluate(() => performance.getEntriesByType("resource").map((entry) => entry.name));
    check("the page is the second deployment", candidateResourceLoadedV1(url, trees, baseline[cohort === "committed" ? "committedTrees" : "currentTrees"], loaded));
    if (oldAsset) {
      const direct = await page.request.get(new URL(oldAsset.path, url).href, { headers: { range: "bytes=0-15" } });
      check("previous asset range is available from the union host", direct.status() === 206 && direct.headers()["content-range"] === "bytes 0-15/" + oldAsset.size && (await direct.body()).equals(oldAsset.expected), String(direct.status()));
      const released = await page.evaluate(() => new Promise((resolve, reject) => {
        const controller = navigator.serviceWorker.controller; if (!controller) return reject(new Error("no controlling worker"));
        const channel = new MessageChannel(), timer = setTimeout(() => reject(new Error("worker release receipt timed out")), 15000);
        channel.port1.onmessage = event => { clearTimeout(timer); channel.port1.close(); resolve(event.data); };
        controller.postMessage("semio.release", [channel.port2]);
      }));
      check("candidate worker retains both release cohorts", Array.isArray(released) && trees.every(tree => released.includes(tree)) && released.some(tree => oldAsset.path.startsWith(tree)));
      const stillCached = await page.evaluate(async hash => Boolean(await (await caches.open("semio-site-release")).match("/semio-release/" + hash)), oldAsset.hash);
      check("previous asset remains in the release cache", stillCached, oldAsset.path);
      const requestsForOld = () => readFileSync(log, "utf8").split("\n").filter(line => { if (!line) return false; try { const row = JSON.parse(line); return row.path === oldAsset.path && row.method === "GET"; } catch { return false; } }).length;
      const beforeRange = requestsForOld();
      const sample = await page.evaluate(async path => { const reply = await fetch(path, { headers: { range: "bytes=0-15" } }); return { status: reply.status, range: reply.headers.get("content-range"), bytes: [...new Uint8Array(await reply.arrayBuffer())] }; }, oldAsset.path);
      check("cached range did not reach the host", requestsForOld() === beforeRange, oldAsset.path);
      check("cached previous asset range survives the update", sample.status === 206 && sample.range === "bytes 0-15/" + oldAsset.size && Buffer.from(sample.bytes).equals(oldAsset.expected), String(sample.status) + " " + sample.range);
    }
    const notice = page.locator("[data-semio-unloaded-documents]"), blocked = await notice.first().isVisible().catch(() => false);
    if (blocked) {
      await page.screenshot({ path: join(work, `notice-${language}.png`) });
      const waiting = page.waitForEvent("download", { timeout: 15000 }).catch(() => null);
      await page.locator('[data-semio-unloaded-action="keep"]').first().click(); await page.waitForTimeout(6000);
      const state = await page.locator("[data-semio-unloaded-state]").first().getAttribute("data-semio-unloaded-state").catch(() => null);
      check("the stored file is kept and work goes on", state === "kept", String(state));
      await page.screenshot({ path: join(work, `kept-${language}.png`) });
      const button = page.locator('[data-semio-unloaded-action="download-kept"]').first(); let bytes = null;
      if (await button.isVisible().catch(() => false)) { await button.click(); const file = await waiting; if (file) bytes = readFileSync(await file.path()); }
      check("the edited file downloads unchanged", bytes !== null && matchesEditedDocument(edited, bytes), `${bytes?.length ?? 0} bytes`);
      await notice.first().getByRole("button", { name: /^(Hide notice|Hinweis ausblenden|Meldung ausblenden)/u }).first().click({ timeout: 3000 }).catch(() => {});
      if (!strict) errors.length = 0;
    } else {
      const upgraded = await nativeModel("upgrade-after-" + language + ".json");
      check("the original wall identities and axes survive the update", sameUpgradeWallsV1(oldModel, upgraded));
    }
    const base = await walls();
    console.log(`${language} documents after the update ${await kept()}`);
    await wall("0, -5"); check("drawing goes on", (await walls()) === base + 1, `${base} to ${await walls()}`);
    await page.reload(); await ready(); check("and is kept over a reload", (await walls()) === base + 1, `${await walls()}`);
    if (!blocked) check("the original wall identities and axes survive reload", sameUpgradeWallsV1(oldModel, await nativeModel("upgrade-reloaded-" + language + ".json"), true));
    check("no notice after the reload", !(await notice.first().isVisible().catch(() => false)));
    check("no refused request", refused.length === 0, refused.slice(0, 3).join(" ")); check("no error", errors.length === 0, JSON.stringify([...new Set(errors)].slice(0, 4)));
    console.log(`${language} documents at the end ${await kept()}`);
    await page.screenshot({ path: join(work, `upgrade-${language}.png`) });
  } catch (error) { check("run", false, String(error.message).split("\n")[0].slice(0, 220)); }
  try {
    if (strict && ownedAsset) appendUpgradeResultV1(results, language, ownedAsset, checks);
  } finally {
    try { await context?.close(); } finally {
      if (host) await stopUpgradeHostV1(host);
      rmSync(profile, { recursive: true, force: true }); rmSync(link, { force: true });
    }
  }
}
if (strict && !failures && results.length === 2) writeFileSync(resultPath, JSON.stringify({ cohort, oldReleaseSha256: rootPins.get("release.json").sha256, results }) + "\n", { flag: "wx" });
process.exit(failures ? 1 : 0);

}
if (import.meta.main) await main();
