/** ⏱️ First and second visit of the site in the installed Chrome against `pages-server.mjs`: every request that reaches the host with its bytes on the wire, the time until the
 * interface shows and until the plan is drawn, with the load of the machine. usage from the repository root: bun measure.mjs <deploy folder> <out folder> [20,100] [latency ms] [max-age s] */
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { freemem, loadavg } from "node:os";
import { join } from "node:path";

const [site, out, widths = "20,100", latency = "30", maxAge = "600"] = process.argv.slice(2);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
mkdirSync(out, { recursive: true });
const port = 6361, url = `http://127.0.0.1:${port}/`, results = [];

/** 🗺️ The plan is drawn when its window holds dark lines. */
async function planDrawn(page) {
  const surface = page.locator('[data-slot="mode-dock-tab"][data-window-id="bim-edit-plan"]');
  if (!(await surface.count())) return false;
  const frame = page.locator("canvas").first();
  if (!(await frame.isVisible())) return false;
  const picture = await frame.screenshot({ timeout: 5000 });
  return page.evaluate(async data => {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()), context = new OffscreenCanvas(image.width, image.height).getContext("2d");
    context.drawImage(image, 0, 0);
    const pixels = context.getImageData(0, 0, image.width, image.height).data;
    let marked = 0;
    for (let at = 0; at < pixels.length; at += 4) if (Math.abs(pixels[at] - pixels[0]) + Math.abs(pixels[at + 1] - pixels[1]) + Math.abs(pixels[at + 2] - pixels[2]) > 150) marked += 1;
    return marked > pixels.length / 4 * 0.004;
  }, picture.toString("base64"));
}

for (const width of widths.split(",")) {
  const profile = join(out, `profile-${width}`), log = join(out, `requests-${width}.jsonl`);
  rmSync(profile, { recursive: true, force: true }); writeFileSync(log, "");
  const server = spawn(process.execPath, [join(import.meta.dir, "pages-server.mjs"), site, String(port), log, width, latency, maxAge], { stdio: "ignore" });
  await Bun.sleep(1000);
  let seen = 0;
  for (const visit of ["first", "second"]) {
    if (visit === "second" && Number(maxAge) < 600) await Bun.sleep((Number(maxAge) + 1) * 1000);
    const before = loadavg()[0], free = freemem();
    const context = await chromium.launchPersistentContext(profile, { channel: "chrome", viewport: { width: 1600, height: 1000 }, locale: "en-GB", args: ["--enable-gpu", "--use-angle=metal"] });
    const page = context.pages()[0] ?? (await context.newPage()), errors = [], milestones = {};
    page.on("pageerror", error => errors.push(String(error).slice(0, 200)));
    page.on("console", line => line.type() === "error" && errors.push(line.text().slice(0, 200)));
    const start = Date.now(), since = () => (Date.now() - start) / 1000;
    await page.goto(url, { timeout: 600000 });
    milestones.document = since();
    while (since() < 600 && !milestones.plan) {
      try {
        if (!milestones.progress && (await page.locator('[role="progressbar"]').count())) milestones.progress = since();
        if (!milestones.interface && (await page.locator("[data-semio-os-ready]").count())) milestones.interface = since();
        if (milestones.interface && (await planDrawn(page))) milestones.plan = since();
      } catch {}
      await Bun.sleep(200);
    }
    await page.screenshot({ path: join(out, `${visit}-${width}.png`) });
    await page.waitForTimeout(8000);
    const rows = readFileSync(log, "utf8").trim().split("\n").filter(Boolean).map(JSON.parse).slice(seen);
    seen += rows.length;
    const result = { visit, mbit: Number(width), latencyMs: Number(latency), maxAge: Number(maxAge), loadBefore: before, loadAfter: loadavg()[0], freeMiB: Math.round(free / 1048576), seconds: milestones, requests: rows.length, wireMB: rows.reduce((sum, row) => sum + row.bytes, 0) / 1e6, revalidated: rows.filter(row => row.status === 304).length, errors: [...new Set(errors)].slice(0, 6), rows: rows.map(row => ({ at: (row.at - start) / 1000, status: row.status, bytes: row.bytes, raw: row.raw, encoding: row.encoding, path: row.path })) };
    results.push(result);
    console.log(JSON.stringify({ ...result, rows: undefined }));
    writeFileSync(join(out, "results.json"), JSON.stringify(results, null, 1));
    await context.close();
  }
  server.kill();
  rmSync(profile, { recursive: true, force: true });
}
