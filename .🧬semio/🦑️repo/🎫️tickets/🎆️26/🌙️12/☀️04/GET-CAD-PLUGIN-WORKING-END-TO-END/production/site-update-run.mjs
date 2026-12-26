/** 🔁️ LAW: an update of the published site never leaves a returning visitor or an open tab with a page that does not work. A server that sends `max-age` like GitHub Pages serves the old folder, then the new one, at one address to one browser with its cache.
 * usage: site-update-run.mjs <old release folder without releases, e.g. v17c> <published folder: new release beside the old files> <release folder A> <max-age seconds>
 * A second release without the first one beside it (the worst case) is derived from A by renaming its release id. */
import { createServer } from "node:http";
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, renameSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";

const [legacy, published, releaseA, maxAge = "30"] = process.argv.slice(2);
const sleep = ms => new Promise(done => setTimeout(done, ms));
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".mjs": "text/javascript", ".json": "application/json", ".css": "text/css", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".ttf": "font/ttf" };
let root = legacy, refuse = null, seen = [];
const server = createServer((request, response) => {
  let path = decodeURIComponent(new URL(request.url, "http://x").pathname);
  if (path.endsWith("/")) path += "index.html";
  seen.push(path);
  const file = join(root, path);
  if (refuse?.test(path)) return void response.writeHead(503, { "cache-control": "no-store" }).end();
  if (!existsSync(file) || !statSync(file).isFile()) return void response.writeHead(404, { "content-type": "text/html", "cache-control": `max-age=${maxAge}` }).end("not found");
  response.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream", "content-length": statSync(file).size, "cache-control": `max-age=${maxAge}` }).end(readFileSync(file));
});
await new Promise(done => server.listen(0, "127.0.0.1", done));
const url = `http://127.0.0.1:${server.address().port}/`;

const releaseOf = folder => readdirSync(join(folder, "r"))[0];
const renamed = (folder, id) => {
  const next = mkdtempSync(join(tmpdir(), "site-release-"));
  cpSync(folder, next, { recursive: true });
  const old = releaseOf(folder);
  renameSync(join(next, "r", old), join(next, "r", id));
  const rewrite = dir => { for (const entry of readdirSync(dir, { withFileTypes: true })) { const path = join(dir, entry.name); if (entry.isDirectory()) rewrite(path); else if (/\.(m?js|css|html|json)$/u.test(entry.name)) { const text = readFileSync(path, "utf8"); if (text.includes(old)) writeFileSync(path, text.replaceAll(old, id)); } } };
  rewrite(next);
  return next;
};
const releaseB = renamed(releaseA, "bbbbbbbbbbbb");
const releaseAandB = renamed(releaseA, "bbbbbbbbbbbb");
cpSync(join(releaseA, "r", releaseOf(releaseA)), join(releaseAandB, "r", releaseOf(releaseA)), { recursive: true });

let failed = 0;
const law = (name, ok, detail = "") => { if (!ok) failed++; console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? ` — ${detail}` : ""}`); };
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const visit = async (context, ms = 90000) => {
  const page = await context.newPage();
  seen = [];
  await page.goto(url).catch(() => {});
  let ready = false;
  for (const t = Date.now(); !ready && Date.now() - t < ms; await sleep(500)) ready = await page.evaluate(() => Boolean(document.querySelector("#cad-play-shape .semio-world-3d-host[data-instances-json]"))).catch(() => false);
  const state = await page.evaluate(() => ({ scripts: [...document.scripts].map(s => s.src).filter(Boolean).join(" "), notice: document.querySelector("#semio-release")?.textContent ?? "" })).catch(() => ({ scripts: "", notice: "" }));
  return { page, ready, ...state, starts: seen.filter(path => path === "/index.html").length };
};
const only = process.env.ONLY?.split(",");
const scenario = async (name, run) => { if (only && !only.includes(name)) return; const context = await browser.newContext({ viewport: { width: 1400, height: 900 } }); refuse = null; try { await run(context); } catch (error) { law(name, false, error.message.split("\n")[0]); } await context.close(); };

for (const [name, wait] of [["legacy-at-once", 0], ["legacy-within", Math.floor(Number(maxAge) / 2)], ["legacy-after-expiry", Number(maxAge) + 5]]) await scenario(name, async context => {
  root = legacy; const first = await visit(context); law(`${name}: old release starts`, first.ready); await first.page.close();
  await sleep(wait * 1000); root = published;
  const next = await visit(context);
  law(`${name}: the update from a release without folders works`, next.ready && !next.notice, `${next.scripts.includes("/r/") ? "new" : "old"} version, start page fetched ${next.starts} times`);
  if (wait > Number(maxAge)) law(`${name}: after expiry it is the new version`, next.scripts.includes("/r/"));
});
for (const [name, wait] of [["gone-at-once", 0], ["gone-after-expiry", Number(maxAge) + 5]]) await scenario(name, async context => {
  root = releaseA; const first = await visit(context); law(`${name}: release A starts`, first.ready); await first.page.close();
  await sleep(wait * 1000); root = releaseB;
  const next = await visit(context);
  law(`${name}: release B starts although A is gone`, next.ready && !next.notice && (wait === 0 || next.scripts.includes("/r/bbbbbbbbbbbb/")), `start page fetched ${next.starts} times`);
});
for (const [name, wait] of [["legacy-partly-at-once", 0], ["legacy-partly-after-expiry", Number(maxAge) + 5]]) await scenario(name, async context => {
  root = legacy; refuse = /\.gz\.\d+$/u; const first = await visit(context, 20000); law(`${name}: without its parts the old release does not start`, !first.ready); await first.page.close();
  await sleep(wait * 1000); refuse = null; root = published;
  const next = await visit(context);
  law(`${name}: it starts after the update`, next.ready && !next.notice, `${next.scripts.includes("/r/") ? "new" : "old"} version`);
});
for (const [name, wait] of [["newer-at-once", 0], ["newer-within", Math.floor(Number(maxAge) / 2)], ["newer-after-expiry", Number(maxAge) + 5]]) await scenario(name, async context => {
  root = releaseA; const first = await visit(context); law(`${name}: release A starts`, first.ready); await first.page.close();
  await sleep(wait * 1000); root = releaseAandB;
  const next = await visit(context);
  law(`${name}: with A kept beside B nothing goes wrong`, next.ready && !next.notice && (wait <= Number(maxAge) || next.scripts.includes("/r/bbbbbbbbbbbb/")), `${next.scripts.includes("/r/bbbbbbbbbbbb/") ? "B" : "A"}, start page fetched ${next.starts} times`);
});
await scenario("partly-cached", async context => {
  root = releaseA; refuse = /\.gz\.\d+$/u; const first = await visit(context, 20000); law("partly-cached: without its parts A does not start", !first.ready); await first.page.close();
  refuse = null; root = releaseB;
  const next = await visit(context);
  law("partly-cached: the old start page and scripts give way to B", next.ready && next.scripts.includes("/r/bbbbbbbbbbbb/"), `start page fetched ${next.starts} times; notice: ${next.notice.slice(0, 60)}`);
});
await scenario("broken-release", async context => {
  root = releaseA; refuse = /\/assets\/[^/]+\.js$/u;
  const broken = await visit(context, 20000);
  await sleep(5000);
  const loads = seen.filter(path => path === "/index.html").length;
  law("broken-release: one fresh load, then a message in two languages, no loop", !broken.ready && loads <= 3 && /could not be loaded/u.test(await broken.page.locator("#semio-release").textContent().catch(() => "")) && /nicht vollständig/u.test(await broken.page.locator("#semio-release").textContent().catch(() => "")), `start page fetched ${loads} times`);
});
await scenario("open-tab", async context => {
  root = releaseA; const tab = await visit(context); law("open-tab: A starts", tab.ready);
  root = releaseB; seen = [];
  await tab.page.evaluate(() => { const id = document.querySelector('script[type="module"]').src.match(/\/r\/[0-9a-f]+\//)[0]; setTimeout(() => import(id + "assets/later-chunk.js"), 0); });
  await sleep(3000);
  const state = await tab.page.evaluate(() => ({ notice: document.querySelector("#semio-release")?.textContent ?? "", ready: Boolean(document.querySelector("#cad-play-shape .semio-world-3d-host")) }));
  law("open-tab: a file that is gone offers the reload and keeps the editor on screen", state.ready && /new version/u.test(state.notice) && seen.filter(path => path === "/index.html").length === 0, state.notice.slice(0, 80));
  await tab.page.locator("#semio-release button").click(); await sleep(15000);
  law("open-tab: the button loads the new release", await tab.page.evaluate(() => Boolean(document.querySelector("#cad-play-shape .semio-world-3d-host")) && [...document.scripts].some(s => s.src.includes("/r/bbbbbbbbbbbb/"))));
});
await browser.close(); server.close();
console.log(failed ? `${failed} FAILED` : "all ok");
process.exit(failed ? 1 : 0);
