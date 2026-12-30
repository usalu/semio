import { join } from "node:path";
import type { Browser } from "playwright";
import { python } from "./command-python.ts";
import { fixtures, out, runSteps, session } from "./journey-kit.ts";

/** 🔬️ One open of the 120-page or the image PDF split into the phases the page can see, each with its time, guest receipts, host turns, guest linear memory and progress texts.
 * With `OPEN_PROFILE_TRACE=1` a CPU trace is kept as well and split into guest phases with their top functions, which needs an engine built with its wasm name section.
 * The message tap and the receipt and turn counts follow `reload-profile.mjs` of ticket NOTE-INFINITE-CANVAS-PRODUCTION-READY (26/12/23).
 * Usage: `PDF_PANE_URL=<address> PDF_BROWSER_SLOTS=3 sh run-one.sh <name> open-profile [long] [images]`; the table is in `<name>.log`.
 * @see ./open-profile-read.py */
const traced = process.env.OPEN_PROFILE_TRACE === "1";
const categories = ["-*", "disabled-by-default-v8.cpu_profiler", "v8.execute", "blink.user_timing", "devtools.timeline", "__metadata"];
const probe = `;(()=>{const found=globalThis.__semioMemories=[];const keep=r=>{for(const v of Object.values((r&&(r.instance??r)).exports??{}))if(v instanceof WebAssembly.Memory&&!found.includes(v))found.push(v);return r;};for(const n of ["instantiate","instantiateStreaming"]){const f=WebAssembly[n];if(f)WebAssembly[n]=(...a)=>f(...a).then(keep);}const I=WebAssembly.Instance;WebAssembly.Instance=function(m,i){const x=new I(m,i);keep(x);return x;};WebAssembly.Instance.prototype=I.prototype;})();\n`;

async function measure(browser: Browser, name: "long" | "images") {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  let probed = 0;
  await context.route(/shard-worker\.js/u, async route => {
    const response = await route.fetch();
    probed++;
    await route.fulfill({ response, body: probe + await response.text() });
  });
  await context.addInitScript(() => {
    const tap: [number, "in" | "out", string, number, string][] = [];
    const size = (value: unknown, depth = 0): number => value instanceof ArrayBuffer ? value.byteLength : ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" && depth < 4 ? Object.values(value).reduce<number>((sum, entry) => sum + size(entry, depth + 1), 0) : 0;
    const kind = (value: unknown) => { const data = value as { kind?: unknown; type?: unknown } | null; return String(data?.kind ?? data?.type ?? ""); };
    Object.defineProperty(window, "__tap", { value: tap });
    const Native = Worker;
    window.Worker = class extends Native {
      name: string;
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        this.name = decodeURIComponent(String(url)).split("/").pop()!.slice(0, 40);
        this.addEventListener("message", event => tap.push([Math.round(performance.now()), "in", this.name, size(event.data), kind(event.data)]));
      }
      override postMessage(data: unknown, transfer?: unknown) {
        tap.push([Math.round(performance.now()), "out", this.name, size(data), kind(data)]);
        super.postMessage(data, transfer as Transferable[]);
      }
    } as typeof Worker;
  });
  const pane = await session(browser, "en-US", `open-${name}`, undefined, { context });
  const page = pane.page;
  const said: string[] = [];
  page.on("console", message => { const text = message.text(); if (/overflow|linear memory|command stalled|render fault|file-open|\[actor\]|\[TRACE\] turn phase/u.test(text)) said.push(`${Date.now()} ${message.type()} ${text.slice(0, 600)}`); });
  const memory: [number, number][] = [];
  let sampling = true;
  const sampler = (async () => {
    while (sampling) {
      for (const worker of page.workers()) {
        const sizes = await Promise.race([worker.evaluate(() => ((globalThis as unknown as { __semioMemories?: WebAssembly.Memory[] }).__semioMemories ?? []).map(found => found.buffer.byteLength)).catch(() => [] as number[]), Bun.sleep(200).then(() => [] as number[])]);
        if (sizes.length) memory.push([await page.evaluate(() => performance.now()), Math.max(...sizes)]);
      }
      await Bun.sleep(250);
    }
  })();
  if (traced) await browser.startTracing(page, { categories, path: join(out, `${name}-trace.json`) });
  const state = () => page.evaluate(() => {
    const canvas = document.querySelector<HTMLCanvasElement>(".semio-canvas-2d-host canvas");
    const data = canvas && canvas.width >= 200 ? canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data : undefined;
    let painted = false;
    for (let i = 0; data && i < data.length && !painted; i += 16) painted = data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20;
    return { now: Math.round(performance.now()), painted, progress: [...document.querySelectorAll('[role="progressbar"], progress')].map(node => `${node.getAttribute("aria-label") ?? ""} ${node.getAttribute("aria-valuenow") ?? node.getAttribute("value") ?? ""}/${node.getAttribute("aria-valuemax") ?? node.getAttribute("max") ?? ""} ${node.getAttribute("aria-valuetext") ?? node.textContent ?? ""}`).join(" | "), pictures: document.querySelectorAll('[id*="pdf-thumbnail-"] img, [id*="pdf-thumbnail-"] canvas').length };
  });
  const marks: Record<string, number> = {};
  const progress: [number, string][] = [];
  let notice = "", watching = true;
  const watcher = (async () => {
    while (watching) {
      const now = await state().catch(() => undefined);
      if (now) {
        if (now.painted) marks.painted ??= now.now;
        if (now.pictures > 0) marks.picture ??= now.now;
        if (progress.at(-1)?.[1] !== now.progress) progress.push([now.now, now.progress]);
      }
      await Bun.sleep(100);
    }
  })();
  try {
    marks.chosen = await page.evaluate(() => { console.timeStamp("sync"); return performance.now(); });
    notice = (await pane.open(join(fixtures, "timing", `${name}.pdf`), 420_000)).notice;
    marks.answered = await page.evaluate(() => performance.now());
    await page.waitForTimeout(12_000);
    marks.settled = await page.evaluate(() => performance.now());
  } finally {
    sampling = false;
    watching = false;
    await Promise.all([sampler, watcher]);
    if (traced) await browser.stopTracing();
    const tap = await page.evaluate(() => (window as unknown as { __tap: [number, "in" | "out", string, number, string][] }).__tap);
    const sent = tap.filter(([at, way, worker, bytes]) => at >= marks.chosen! && way === "out" && worker.includes("shard") && bytes >= 4096).map(([at]) => at);
    const borders = ([["before transfer", marks.chosen], ["transfer", sent[0]], ["import (decode, digest, snapshot, genesis, store write)", sent.at(-1)], ["first render", marks.answered], ["thumbnails and settling", marks.painted && marks.answered && Math.max(marks.painted, marks.answered)]] as const).filter((border): border is readonly [typeof border[0], number] => typeof border[1] === "number");
    const rows = borders.map(([phase, from], index) => {
      const to = borders[index + 1]?.[1] ?? marks.settled ?? from;
      const within = tap.filter(([at]) => at >= from && at < to);
      return { phase, fromMs: Math.round(from - marks.chosen!), ms: Math.round(to - from), receipts: within.filter(row => row[4] === "original-turn-receipt").length, hostTurns: within.filter(row => row[1] === "out" && row[4] === "turn").length, messages: within.length, memoryMB: Math.round(Math.max(0, ...memory.filter(([at]) => at >= from && at < to).map(([, bytes]) => bytes)) / 1_048_576) };
    });
    const table = [`OPEN ${name}: ${notice || "no notice"}`, ...rows.map(row => JSON.stringify(row)), `memory probe on ${probed} worker script(s); first painted page ${marks.painted ? Math.round(marks.painted - marks.chosen!) : "never"} ms; first thumbnail ${marks.picture ? Math.round(marks.picture - marks.chosen!) : "never"} ms`, `progress: ${progress.slice(0, 40).map(([at, text]) => `${Math.round(at - marks.chosen!)}:${text.trim().slice(0, 80)}`).join(" ; ")}`, ...said.filter(line => /overflow|linear memory|render fault|\[actor\]/u.test(line)).slice(0, 12)].join("\n");
    console.log(table);
    await Bun.write(join(out, `${name}-phases-page.txt`), `${table}\n`);
    await Bun.write(join(out, `${name}-open.json`), JSON.stringify({ notice, marks, rows, turns: tap.filter(row => row[1] === "in").map(row => row[0]), memory, probed, said, progress, faults: pane.faults.map(fault => fault.slice(0, 600)), tap }));
    await context.close();
  }
  if (!traced) return;
  const read = Bun.spawnSync([...python, join(import.meta.dir, "open-profile-read.py"), out, name], { stdout: "pipe", stderr: "pipe" });
  console.log(`${read.stdout}${read.stderr}`);
}

await runSteps(["long"], { long: browser => measure(browser, "long"), images: browser => measure(browser, "images") });
