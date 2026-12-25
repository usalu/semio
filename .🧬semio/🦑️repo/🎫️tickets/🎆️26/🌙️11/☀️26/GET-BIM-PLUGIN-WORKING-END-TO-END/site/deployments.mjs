/** 🔁️ Two consecutive deployments in a real browser: after the second one is up, a page from the cache runs wholly on the first, a reloaded page wholly on the second, and an unchanged
 * component is not fetched again. usage from the repository root: bun deployments.mjs <first deploy folder> <second deploy folder, finished over a copy of the first> <work folder> */
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [first, second, work] = process.argv.slice(2).map(path => resolve(path));
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
mkdirSync(work, { recursive: true });
const link = join(work, "current"), log = join(work, "requests.jsonl"), profile = join(work, "profile"), port = 6362, url = `http://127.0.0.1:${port}/`;
const point = to => { rmSync(link, { force: true }); symlinkSync(to, link); };
const release = folder => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
const trees = { first: release(first), second: release(second) }, only = { first: trees.first.filter(tree => !trees.second.includes(tree)), second: trees.second.filter(tree => !trees.first.includes(tree)) };
point(first); writeFileSync(log, ""); rmSync(profile, { recursive: true, force: true });
const server = spawn(process.execPath, [join(import.meta.dir, "pages-server.mjs"), link, String(port), log, "0", "0"], { stdio: "ignore" });
await Bun.sleep(1000);
const context = await chromium.launchPersistentContext(profile, { channel: "chrome", viewport: { width: 1600, height: 1000 } }), page = context.pages()[0] ?? (await context.newPage());
const errors = [], used = new Set();
let failures = 0, seen = 0;
page.on("pageerror", error => errors.push(String(error).slice(0, 200)));
page.on("console", line => line.type() === "error" && errors.push(line.text().slice(0, 200)));
context.on("request", request => used.add(decodeURIComponent(new URL(request.url()).pathname)));
const asked = () => { const rows = readFileSync(log, "utf8").trim().split("\n").filter(Boolean).map(JSON.parse), fresh = rows.slice(seen); seen = rows.length; return fresh; };
const check = (name, holds, detail = "") => { if (!holds) failures += 1; console.log(`${holds ? "ok" : "FAILED"} ${name}${detail ? ` ${detail}` : ""}`); };
const visit = async (name, run, mine, other) => {
  used.clear(); asked();
  await run();
  await page.waitForSelector("[data-semio-os-ready]", { state: "attached", timeout: 180000 }); await page.waitForTimeout(10000);
  const rows = asked(), from = list => [...used].filter(path => list.some(tree => path.startsWith(tree)));
  check(`${name}: files of its own deployment`, from(only[mine]).length > 0 || rows.length === 0, `${from(only[mine]).length}`);
  check(`${name}: none of the other deployment`, from(only[other]).length === 0, from(only[other]).slice(0, 3).join(" "));
  check(`${name}: every request answered`, rows.every(row => row.status < 400), rows.filter(row => row.status >= 400).map(row => row.path).slice(0, 3).join(" "));
  return rows;
};
await visit("first deployment", () => page.goto(url), "first", "second");
point(second);
await visit("return within ten minutes", async () => { await page.goto("about:blank"); await page.goto(url); }, "first", "second");
const reloaded = await visit("reload", () => page.reload(), "second", "first");
check("the unchanged component comes from the browser", !reloaded.some(row => row.raw >= 1_000_000 && row.path.endsWith(".wasm.gz.bin")), `${reloaded.length} requests, ${(reloaded.reduce((sum, row) => sum + row.bytes, 0) / 1e6).toFixed(2)} MB`);
const again = await visit("visit after the reload", async () => { await page.goto("about:blank"); await page.goto(url); }, "second", "first");
check("nothing below a hashed folder is asked twice", !again.some(row => trees.second.some(tree => row.path.startsWith(tree))), again.map(row => row.path).join(" "));
check("no errors", errors.length === 0, JSON.stringify([...new Set(errors)].slice(0, 5)));
await context.close(); server.kill(); rmSync(profile, { recursive: true, force: true }); unlinkSync(link);
process.exit(failures ? 1 : 0);
