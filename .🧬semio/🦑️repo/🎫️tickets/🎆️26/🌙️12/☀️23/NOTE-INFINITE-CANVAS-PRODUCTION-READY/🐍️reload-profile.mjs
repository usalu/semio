/** 🔬️ Where a reload of a kept note goes: builds a note of `PICTURES` pictures (or `TEXTS` text blocks), then traces the CPU
 * of every renderer thread and every page–worker message from the reload until the blocks are there again:
 * `RECORD=<file>` restores a kept note (every stored record and the page's marks) instead of building one; every built note is
 * kept that way under `TRACE_DIR`. `BUILD_ONLY=1` stops after keeping it.
 *
 * `SEMIO_PROBE_URL=… PICTURES=12 node 🐍️reload-profile.mjs`, then `python3 🐍️reload-read.py`. Counts guest receipts and host
 * turns per phase. Traces and message logs are kept, never overwritten, under `TRACE_DIR` (else beside the report).
 *
 * The phases are what the page can see: `boot` until the first 4 KiB command page leaves, `ingress` until the last one,
 * `admission` until the load shows progress, `decode` while its completed count equals its total, `replay` from the first
 * time it falls behind until the progress goes away, `scene` until every block is shown. The decode/replay boundary is read
 * from the progress numbers and is an inference about the guest, not a guest timestamp. */
import { randomFillSync } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PNG } from "pngjs";
import { dump, restore } from "./🐍️kept-records.mjs";
import { journey, url, deliver, blocks, canonical, clearNote, focusCanvas, insert, ready, select, settled, spot, until, persisted } from "./🐍️journey-lib.mjs";

const pictures = Number(process.env.PICTURES ?? 12);
const texts = Number(process.env.TEXTS ?? 0);
const edits = Number(process.env.EDITS ?? 0);
const label = process.env.LABEL ?? `reload-${pictures}p-${texts}t`;
const noise = (seed) => {
  const picture = new PNG({ width: 105, height: 105 });
  randomFillSync(picture.data);
  picture.data[0] = seed;
  return PNG.sync.write(picture).toString("base64");
};
const TAP = () => {
  const tap = [];
  const size = (value, depth = 0) => (value instanceof ArrayBuffer ? value.byteLength : ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" && depth < 4 ? Object.values(value).reduce((sum, entry) => sum + size(entry, depth + 1), 0) : 0);
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(url, options) {
      super(url, options);
      const name = decodeURIComponent(String(url)).split("/").pop().slice(0, 30);
      this.__name = name;
      this.addEventListener("message", (event) => tap.push([Math.round(performance.now()), "in", name, size(event.data), String(event.data?.kind ?? event.data?.type ?? "")]));
    }
    postMessage(data, transfer) {
      tap.push([Math.round(performance.now()), "out", this.__name, size(data), String(data?.kind ?? data?.type ?? "")]);
      return super.postMessage(data, transfer);
    }
  };
  window.__tap = tap;
};

await journey(label, async (page, { check, out, browser }) => {
  const source = process.env.RECORD ? JSON.parse(readFileSync(process.env.RECORD, "utf8")) : null;
  if (!source) await clearNote(page);
  for (let index = 0; index < (source ? 0 : texts); index += 1) {
    const had = (await blocks(page)).length;
    await deliver(page, "paste", { strings: { "text/plain": `${index} ${"plain text of a long note. ".repeat(Math.ceil(Number(process.env.TEXTSIZE ?? 24) / 27))}` } });
    await until(page, (now) => now.length > had, 30000);
  }
  for (let index = 0; index < (source ? 0 : pictures); index += 1) {
    const had = (await blocks(page)).length;
    await deliver(page, "drop", { files: [{ name: `noise-${index}.png`, type: "image/png", base64: noise(index) }] }, await spot(page, 0.1 + (index % 6) * 0.14, 0.15 + (Math.floor(index / 6) % 4) * 0.2));
    await until(page, (now) => now.length > had, 60000);
  }
  if (edits > 0 && !source) {
    const block = await insert(page, "note.sticky", await spot(page, 0.4, 0.4));
    await select(page, block.id);
    await focusCanvas(page);
    for (let index = 1; index < edits; index += 1) {
      await page.keyboard.press(index % 40 < 20 ? "ArrowRight" : "ArrowLeft");
      await page.waitForTimeout(Number(process.env.GAP_MS ?? 400));
    }
    await settled(page, 1500, 180000);
  }
  const round = async (name) => {
  if (!source) await persisted(page, "", 60000);
  let count = source ? 0 : (await blocks(page)).length;
  let wanted = source ? "" : await canonical(page);
  const keep = process.env.TRACE_DIR ?? out;
  mkdirSync(keep, { recursive: true });
  if (source) {
    await page.goto(new URL("favicon.svg", url).href);
    await restore(page, source);
    count = source.blocks;
    wanted = source.wanted;
  } else writeFileSync(join(keep, `${label}-${name}.record.json`), JSON.stringify({ ...(await dump(page)), blocks: count, wanted }));
  if (process.env.BUILD_ONLY === "1") return false;
  const bytes = source ? null : await page.evaluate(() => new Promise((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => { const ask = request.result.transaction("documents").objectStore("documents").getAll(); ask.onsuccess = () => {
    const largest = ask.result.map((value) => value.archive).filter(Boolean).sort((left, right) => right.length - left.length)[0];
    let at = 1;
    const varint = () => { let value = 0, scale = 1; for (;;) { const byte = largest[at++]; value += (byte & 127) * scale; if (byte < 128) return value; scale *= 128; } };
    const pack = varint();
    at += pack;
    const history = varint();
    let records = 0, biggest = 0, walked = 0;
    const kinds = {};
    const end = at + history;
    for (at += 32; at < end; records += 1) {
      const length = varint();
      kinds[largest[at]] = (kinds[largest[at]] ?? 0) + 1;
      biggest = Math.max(biggest, length);
      at += length + 8;
      walked += length;
    }
    resolve({ total: largest.length, pack, history, records, biggest, walked, exact: at === end, kinds }); }; }; }));
  console.log(name, "stored", JSON.stringify(bytes), "blocks", count);
  const kept = process.env.TRACE_DIR ?? out;
  mkdirSync(kept, { recursive: true });
  const stamp = `${label}-${name}-${new Date().toISOString().replace(/[:.]/g, "-")}`;
  const traced = process.env.NOTRACE !== "1";
  if (traced) await browser.startTracing(page, { path: join(kept, `${stamp}.trace.json`), categories: ["-*", "devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-v8.cpu_profiler", "v8.execute", "toplevel", "blink.user_timing", "__metadata"] });
  const started = Date.now();
  if (source) await page.goto(url, { waitUntil: "domcontentloaded" });
  else await page.reload({ waitUntil: "domcontentloaded" });
  const marks = {};
  const state = () => page.evaluate(() => ({ now: Math.round(performance.now()), ready: Boolean(document.querySelector("[data-semio-os-ready]")), ids: document.querySelectorAll("[data-ink-block-id]").length, progress: [...document.querySelectorAll('[role="progressbar"], progress')].map((node) => node.getAttribute("aria-label") ?? node.textContent).join(" | "), bars: [...document.querySelectorAll('[role="progressbar"], progress')].map((node) => [node.getAttribute("aria-label") ?? "", node.getAttribute("aria-valuenow") ?? node.getAttribute("value"), node.getAttribute("aria-valuemax") ?? node.getAttribute("max"), node.getAttribute("aria-valuetext") ?? node.textContent ?? ""]) })).catch(() => null);
  const shown = [];
  const samples = [];
  const due = (process.env.SHOTS ?? "").split(",").filter(Boolean).map(Number);
  for (;;) {
    if (due.length && Date.now() - started > due[0] * 1000) await page.screenshot({ path: join(out, `at-${due.shift()}s.png`) });
    const now = await state();
    if (now) {
      if (now.ready) marks.ready ??= now.now;
      if (now.ids > 0) marks.firstBlock ??= now.now;
      if (now.progress && shown.at(-1)?.[1] !== now.progress) shown.push([now.now, now.progress]);
      samples.push([now.now, now.bars, now.ids]);
      if (now.ready && now.ids >= count) { marks.allBlocks = now.now; break; }
    }
    if (Date.now() - started > Number(process.env.RELOAD_MS ?? 150000)) break;
    await page.waitForTimeout(100);
  }
  if (traced) await browser.stopTracing();
  const tap = await page.evaluate(() => window.__tap);
  const pages = tap.filter(([, way, name, size]) => way === "out" && name.includes("shard") && size >= 4096).map(([at]) => at);
  const loading = samples.filter(([, bars]) => bars.some(([name]) => /document load|dokument/iu.test(name)));
  const behind = loading.find(([, bars]) => bars.some(([, value, maximum, text]) => {
    const counted = /(\d[\d.,]*)\s*(?:\/|of|von)\s*(\d[\d.,]*)/u.exec(text);
    const [done, total] = value !== null && maximum !== null ? [Number(value), Number(maximum)] : counted === null ? [0, 0] : [Number(counted[1].replace(/\D/g, "")), Number(counted[2].replace(/\D/g, ""))];
    return total > 0 && done < total;
  }));
  const boundaries = [["boot", 0], ["ingress", pages[0]], ["admission", pages.at(-1)], ["decode", loading[0]?.[0]], ["replay", behind?.[0]], ["scene", loading.at(-1)?.[0]]].filter(([, at]) => at !== undefined);
  const phases = boundaries.map(([name, from], index) => {
    const to = boundaries[index + 1]?.[1] ?? marks.allBlocks ?? tap.at(-1)[0];
    const within = tap.filter(([at]) => at >= from && at < to);
    return { phase: name, fromMs: from, ms: to - from, receipts: within.filter(([, , , , kind]) => kind === "original-turn-receipt").length, hostTurns: within.filter(([, way, , , kind]) => way === "out" && kind === "turn").length };
  });
  console.table(phases);
  const counted = samples.flatMap(([, bars]) => bars.map((bar) => bar[3])).filter((text) => /\d+ of \d+/u.test(text)).at(-1);
  console.log(name, "load counter at its end:", counted ?? "none", "receipts in all:", tap.filter((row) => row[4] === "original-turn-receipt").length);
  const record = JSON.stringify({ marks, count, bytes, phases, progress: shown, samples, tap });
  writeFileSync(join(out, `${name}.tap.json`), record);
  writeFileSync(join(kept, `${stamp}.tap.json`), record);
  check(`${name}: every block is back`, marks.allBlocks !== undefined, { count, marks, wall: Date.now() - started, progress: shown.slice(0, 6) });
  if (marks.allBlocks === undefined) return false;
  await ready(page, 180000);
  await settled(page, 1500, 120000);
  check(`${name}: the document is the same`, (await canonical(page)) === wanted, { blocks: (await blocks(page)).length });
  return true;
  };
  if (!(await round("first"))) return;
  const before = (await blocks(page)).length;
  const added = await insert(page, "note.sticky", await spot(page, 0.92, 0.9)).catch(() => null);
  check("an edit after the reload works", Boolean(added), { before, after: (await blocks(page)).length });
  if (process.env.ROUNDS !== "1") await round("second");
}, { initScript: TAP });
