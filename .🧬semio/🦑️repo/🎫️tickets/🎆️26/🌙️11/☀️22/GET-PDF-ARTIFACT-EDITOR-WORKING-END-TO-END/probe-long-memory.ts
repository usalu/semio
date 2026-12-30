/** 🧮️ Opens one PDF per own browser and reports open time, memory per browser process while it opens, then page switches, zooms and the Pages window's rows and pictures. */
import { spawnSync } from "node:child_process";
import { basename } from "node:path";
import { BROWSER_ARGS, chromium, session } from "./journey-kit.ts";

const OPEN_BOUND_MS = Number(process.env.PDF_OPEN_BOUND_MS ?? 120_000);
type Row = { pid: number; parent: number; megabytes: number; role: string };

/** 🌳️ The resident memory of every process below this script that belongs to the browser. */
function browserTree(): Row[] {
  const rows = spawnSync("ps", ["-axo", "pid=,ppid=,rss=,command="], { encoding: "utf8", maxBuffer: 1 << 26 }).stdout.split("\n").map(line => /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)$/u.exec(line)).filter(match => match !== null).map(match => ({ pid: Number(match[1]), parent: Number(match[2]), megabytes: Math.round(Number(match[3]) / 1024), role: /--type=([\w-]+)/u.exec(match[4]!)?.[1] ?? "main" }));
  const below = new Set([process.pid]), found: Row[] = [];
  for (let grew = true; grew;) {
    grew = false;
    for (const row of rows) if (!below.has(row.pid) && below.has(row.parent)) { below.add(row.pid); found.push(row); grew = true; }
  }
  return found.filter(row => row.role !== "main" || row.megabytes > 0);
}

const footprint = (rows: Row[]) => rows.reduce((total, row) => {
  const text = spawnSync("/usr/bin/footprint", ["-p", String(row.pid)], { encoding: "utf8" }).stdout ?? "";
  const match = /phys_footprint:\s*([\d.]+)\s*(KB|MB|GB)/u.exec(text);
  return total + (match ? Number(match[1]) * ({ KB: 1 / 1024, MB: 1, GB: 1024 })[match[2] as "KB" | "MB" | "GB"] : 0);
}, 0);

for (const path of process.argv.slice(2)) {
  const browser = await chromium.launch({ args: BROWSER_ARGS });
  let closed = false;
  browser.on("disconnected", () => { closed = true; });
  const pane = await session(browser, "en-US", `long-${basename(path)}`);
  const samples: { at: number; megabytes: number }[] = [];
  const started = Date.now();
  const booted = Math.round(footprint(browserTree()));
  let opening = true;
  const sampler = (async () => { while (opening && !closed) { samples.push({ at: Date.now() - started, megabytes: Math.round(footprint(browserTree())) }); await new Promise(resolve => setTimeout(resolve, 1000)); } })();
  const result = await pane.open(path, OPEN_BOUND_MS).catch(error => ({ notice: String(error).slice(0, 300) }));
  const opened = Date.now() - started;
  await new Promise(resolve => setTimeout(resolve, 4000));
  opening = false;
  await sampler;
  const report: Record<string, unknown> = { file: basename(path), booted, opened, notice: result.notice.slice(0, 400), closed, peak: Math.max(...samples.map(sample => sample.megabytes)), settled: samples.at(-1)?.megabytes, roles: closed ? [] : browserTree().map(row => `${row.role}:${row.megabytes}`) };
  if (!closed && /file-opened/u.test(result.notice)) {
    report.pages = await pane.page.evaluate(() => {
      const rows = [...document.querySelectorAll('[id*="pdf-thumbnail-"]')];
      return { rows: rows.length, pictures: rows.filter(row => row.querySelector("img,canvas,svg[data-page-preview],picture")).length, sample: rows[0]?.outerHTML.slice(0, 1500) ?? "" };
    });
    report.canvas = await pane.page.evaluate(() => [...document.querySelectorAll("canvas")].map(canvas => `${canvas.width}x${canvas.height}`));
    const heap = await pane.context.newCDPSession(pane.page);
    await heap.send("Performance.enable");
    report.heap = Math.round(((await heap.send("Performance.getMetrics")).metrics.find(metric => metric.name === "JSHeapUsedSize")?.value ?? 0) / 1048576);
    await pane.shot(`long-${basename(path)}`);
  }
  console.log(JSON.stringify(report, null, 1));
  if (!closed) await browser.close();
}
