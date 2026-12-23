/** 🔬️ Runs the host video importer from the dev server in a private headless browser with a recording dispatch, once through WebCodecs and once through the `<video>` element (the independent oracle for frame times, content and rotation). Usage (repo root): node <this file> <video>... ; env PROBE_CHANNEL, ROTATE (degrees written into the video track matrix first). */
import { chromium } from "playwright";
import { readFileSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts");
const moduleUrl = `http://127.0.0.1:60345/@fs${encodeURI(root)}`;
const browser = await chromium.launch({ headless: true, channel: process.env.PROBE_CHANNEL ?? "chrome", args: ["--use-angle=metal", "--ignore-gpu-blocklist"] });
const page = await browser.newPage();
await page.route("**/phone-video-oracle", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html><input type=file>" }));
await page.goto("http://127.0.0.1:60345/phone-video-oracle");
page.on("console", (message) => { if (message.type() === "warning") console.log("console", message.text().slice(0, 200)); });
for (const file of process.argv.slice(2)) {
  const bytes = readFileSync(file);
  const rotate = Number(process.env.ROTATE ?? 0);
  if (rotate) {
    let at = -1;
    for (let next = bytes.indexOf("tkhd"); next >= 0; next = bytes.indexOf("tkhd", next + 4)) at = next;
    const matrix = at + 4 + 40;
    const [a, b, c, d] = { 90: [0, 1, -1, 0], 180: [-1, 0, 0, -1], 270: [0, -1, 1, 0] }[rotate];
    for (const [offset, value] of [[0, a], [4, b], [12, c], [16, d]]) bytes.writeInt32BE(value * 65536, matrix + offset);
  }
  let chosen = resolve(file);
  if (rotate) {
    chosen = join(resolve(file, ".."), `rotated-${basename(file)}`);
    writeFileSync(chosen, bytes);
  }
  await page.locator("input").setInputFiles(chosen);
  const report = await page.evaluate(async (url) => {
    const { runMediaFramesV1 } = await import(url);
    const file = document.querySelector("input").files[0];
    const effect = { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 5, maxFrames: 24, maxLongEdgePx: Number(window.__edge ?? 640), fpsHint: 0 };
    const pixels = async (dataUrl) => {
      const bitmap = await createImageBitmap(await (await fetch(dataUrl)).blob());
      const canvas = new OffscreenCanvas(64, 36);
      const context = canvas.getContext("2d");
      context.drawImage(bitmap, 0, 0, 64, 36);
      return context.getImageData(0, 0, 64, 36).data;
    };
    const run = async (tier) => {
      const saved = window.VideoDecoder;
      let decodedPictures = 0;
      window.VideoDecoder = tier === "element" ? undefined : class extends saved { constructor(init) { super({ ...init, output: (frame) => { decodedPictures += 1; init.output(frame); } }); } };
      const frames = [];
      let staged = "";
      let done = null;
      const notices = [];
      const started = performance.now();
      const outcome = await runMediaFramesV1(effect, { blob: file, name: file.name }, async (action, args) => {
        if (action === "done") done = args;
        if (action !== "frame") return;
        staged += args.payload;
        if (args.chunk + 1 === args.chunkCount) {
          frames.push({ ms: args.timestampMs, width: args.width, height: args.height, chunks: args.chunkCount, url: staged });
          staged = "";
        }
      }, { actions: [] }, new AbortController().signal, undefined, undefined, (notice) => notices.push(notice.code)).finally(() => { window.VideoDecoder = saved; });
      return { outcome, frames, done, notices, decodedPictures, seconds: (performance.now() - started) / 1000 };
    };
    const decoded = await run("webcodecs");
    const played = await run("element");
    const differences = [];
    for (let index = 0; index < Math.min(decoded.frames.length, played.frames.length); index += 1) {
      const [left, right] = [await pixels(decoded.frames[index].url), await pixels(played.frames[index].url)];
      let sum = 0;
      for (let at = 0; at < left.length; at += 1) sum += Math.abs(left[at] - right[at]);
      differences.push(sum / left.length);
    }
    const neighbour = decoded.frames.length > 1 ? await (async () => { const [a, b] = [await pixels(decoded.frames[0].url), await pixels(decoded.frames[1].url)]; let sum = 0; for (let at = 0; at < a.length; at += 1) sum += Math.abs(a[at] - b[at]); return sum / a.length; })() : 0;
    const summary = ({ outcome, frames, done, notices, decodedPictures, seconds }) => ({ outcome, decodedPictures, count: frames.length, size: frames[0] && `${frames[0].width}x${frames[0].height}`, firstMs: frames[0] && Math.round(frames[0].ms), lastMs: frames.length && Math.round(frames.at(-1).ms), durationMs: done && Math.round(done.durationMs), codec: done?.codec, notices, maxChunks: Math.max(0, ...frames.map((frame) => frame.chunks)), seconds: +seconds.toFixed(1) });
    return { webcodecs: summary(decoded), element: summary(played), sameTimes: decoded.frames.length === played.frames.length && decoded.frames.every((frame, index) => Math.abs(frame.ms - played.frames[index].ms) < 0.01), meanPixelDifference: +(differences.reduce((a, b) => a + b, 0) / Math.max(1, differences.length)).toFixed(2), worstPixelDifference: +Math.max(0, ...differences).toFixed(2), neighbourFrameDifference: +neighbour.toFixed(2) };
  }, moduleUrl);
  console.log(basename(file), rotate ? `rotated ${rotate}` : "", JSON.stringify(report));
}
await browser.close();
