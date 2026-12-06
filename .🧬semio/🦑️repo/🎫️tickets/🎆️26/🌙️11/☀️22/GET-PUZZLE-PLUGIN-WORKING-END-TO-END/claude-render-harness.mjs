/** 🖼️ Serves the retained Puzzle story bundle and drives it in headless Chromium in English and German. */
import { createServer } from "node:http";
import { readFileSync, readdirSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join, extname, resolve } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2]);
const out = resolve(process.argv[3]);
const exe = process.argv[4];
mkdirSync(out, { recursive: true });
const types = { ".mjs": "text/javascript", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".html": "text/html" };
const css = readdirSync(join(root, "assets")).filter(f => f.endsWith(".css")).map(f => `<link rel=stylesheet href="assets/${f}">`).join("");
const page = `<!doctype html><meta charset=utf-8>${css}<body style="margin:0"><div id=root style="height:100vh"></div><script type=module>
import * as story from "./STORY.mjs";
import { j } from "./🟦️-BXNVWf65.mjs";
import { __rootClient as c } from "./🟦️-BXNVWf65.mjs";
const q = new URLSearchParams(location.search);
const s = story[q.get("story")];
const args = { ...(story.default.args ?? {}), ...(s.args ?? {}), ...JSON.parse(q.get("args") ?? "{}") };
const Cmp = story.default.component;
c.createRoot(document.getElementById("root")).render(j.jsx(Cmp, args));
window.__ready = true;
</script>`;
const server = createServer((req, res) => {
  const url = new URL(req.url, "http://x");
  let path = decodeURIComponent(url.pathname);
  if (path === "/index.html") { res.setHeader("content-type", "text/html"); return res.end(page.replace("STORY", url.searchParams.get("m"))); }
  const m = path.match(/^\/renderer-modules\/([^/]+)\/(.+)$/);
  const dirs = { "compiler-fonts": "🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts", "canvas-fonts": "🧰️framework/🔨️modules/🖼️canvas/🖼️assets", "icon-pack": "🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🔤️shortcodes" };
  const file = m && dirs[m[1]] ? join("/home/deck/semio", dirs[m[1]], m[2]) : join(root, path);
  if (!existsSync(file)) { res.statusCode = 404; return res.end(); }
  let body = readFileSync(file);
  if (path.includes("BXNVWf65")) body = Buffer.from(body.toString("utf8") + "\nexport const __rootClient = requireClient();\n");
  res.setHeader("content-type", types[extname(file)] ?? "application/octet-stream");
  res.end(body);
});
await new Promise(r => server.listen(0, "127.0.0.1", r));
const base = `http://127.0.0.1:${server.address().port}`;
const launch = () => chromium.launch({ executablePath: exe, headless: false, dumpio: !!process.env.DUMPIO, args: JSON.parse(process.env.CHROME_ARGS) });
const report = [];
let browser;
const stories = JSON.parse(process.argv[5]);
const locales = (process.argv[6] ?? "en-US,de-DE").split(",");
const paintedFraction = async (ctx, buffer) => { const q = await ctx.newPage(); const f = await q.evaluate(async b64 => { const bmp = await createImageBitmap(await (await fetch("data:image/png;base64," + b64)).blob()); const c = new OffscreenCanvas(bmp.width, bmp.height); const g = c.getContext("2d"); g.drawImage(bmp, 0, 0); const d = g.getImageData(0, 0, bmp.width, bmp.height).data; const seen = new Set(); let ink = 0; for (let i = 0; i < d.length; i += 4) { if (d[i] < 245 || d[i + 1] < 245 || d[i + 2] < 245) ink++; if (seen.size < 64) seen.add((d[i] << 16) | (d[i + 1] << 8) | d[i + 2]); } return { ink: ink / (d.length / 4), colors: seen.size }; }, buffer.toString("base64")); await q.close(); return f; };
for (const locale of locales) for (const row of stories) for (let attempt = 1; attempt <= 2; attempt++) {
  browser = await launch();
  const ctx = await browser.newContext({ locale, viewport: { width: 1280, height: 800 } });
  const p = await ctx.newPage();
  const errors = [];
  p.on("pageerror", e => errors.push("pageerror: " + e.message));
  p.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  p.on("response", r => { if (r.status() === 404) errors.push("404 " + r.url()); });
  const tag = `${row.m}-${row.story}-${row.role}-${locale.slice(0, 2)}`;
  const steps = [];
  const shot = async name => { await p.screenshot({ path: join(out, `claude-render-${tag}-${name}.png`) }); };
  const dump = async () => p.evaluate(() => ({ debug: [...document.querySelectorAll("pre")].map(e => e.textContent.slice(0, 400)), groups: [...document.querySelectorAll("[role=group]")].map(e => e.getAttribute("aria-label")), canvases: document.querySelectorAll("canvas").length, text: document.body.innerText.slice(0, 300) }));
  try {
    await p.goto(`${base}/index.html?m=${row.m}&story=${row.story}&args=${encodeURIComponent(JSON.stringify(row.args ?? {}))}`);
    await p.waitForFunction(() => window.__ready, null, { timeout: 30000 });
    await p.waitForSelector("canvas", { timeout: 60000 });
    await p.waitForTimeout(3000);
    steps.push({ step: "open", ...(await dump()) });
    await shot("1-open");
    const paint = await paintedFraction(ctx, await p.screenshot());
    steps.push({ step: "paint", ...paint });
    if (paint.ink < 0.0005 || paint.colors < 3) throw new Error("Blank render: " + JSON.stringify(paint));
    const c = await p.$("canvas:not([aria-hidden=true])");
    const box = await c.boundingBox();
    await p.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await p.waitForTimeout(800);
    steps.push({ step: "click", ...(await dump()) }); await shot("2-click");
    await p.keyboard.press("ControlOrMeta+a"); await p.waitForTimeout(800);
    steps.push({ step: "selectAll", ...(await dump()) }); await shot("3-selectall");
    if (row.role === "editor") {
      await p.keyboard.press("Delete"); await p.waitForTimeout(800);
      steps.push({ step: "delete", ...(await dump()) }); await shot("4-delete");
      await p.keyboard.press("ControlOrMeta+z"); await p.waitForTimeout(800);
      steps.push({ step: "undo", ...(await dump()) }); await shot("5-undo");
      await p.keyboard.press("ControlOrMeta+Shift+z"); await p.waitForTimeout(800);
      steps.push({ step: "redo", ...(await dump()) }); await shot("6-redo");
    }
    await p.evaluate(() => { document.getElementById("root").innerHTML = ""; });
    await p.waitForTimeout(500);
    steps.push({ step: "close" });
    if (errors.some(e => e.startsWith("pageerror"))) throw new Error("Page errors: " + errors.filter(e => e.startsWith("pageerror")).join(" | "));
  } catch (e) { steps.push({ step: "FAIL", error: String(e).slice(0, 600) }); try { await shot("fail"); } catch {} }
  if (steps.at(-1).step === "FAIL" && attempt < 2) { try { await browser.close(); } catch {} continue; }
  report.push({ tag, locale, attempt, steps, errors }); writeFileSync(join(out, "claude-render-report.json"), JSON.stringify(report, null, 2));
  try { await browser.close(); } catch {}
  break;
}
writeFileSync(join(out, "claude-render-report.json"), JSON.stringify(report, null, 2));
server.close();
console.log(report.map(r => `${r.tag}: ${r.steps.map(s => s.step).join(">")} errors=${r.errors.length}`).join("\n"));
