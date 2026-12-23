/** 🎥️ Records phone-like test clips (moving texture, frame counter, audio tone) with the installed Chrome's MediaRecorder, then transcodes them with macOS `avconvert` to non-fragmented H.264 and HEVC QuickTime files. Usage (repo root): node <this file> <seconds> <width> <height> <name>. */
import { chromium } from "playwright";
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [seconds = "70", width = "1920", height = "1080", name = "walk"] = process.argv.slice(2);
const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "phone-video");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, channel: "chrome", args: ["--autoplay-policy=no-user-gesture-required"] });
const page = await browser.newPage();
await page.goto("http://127.0.0.1:60345/favicon.ico").catch(() => {});
const result = await page.evaluate(async ({ seconds, width, height }) => {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  let state = 7;
  const random = () => ((state = (state * 48271) % 2147483647) / 2147483647);
  const blocks = Array.from({ length: 900 }, () => [random() * width * 2, random() * height, 12 + random() * 60, `hsl(${random() * 360} 70% ${20 + random() * 60}%)`]);
  const startedAt = performance.now();
  const draw = () => {
    const t = (performance.now() - startedAt) / 1000;
    context.fillStyle = "#777";
    context.fillRect(0, 0, width, height);
    for (const [x, y, size, color] of blocks) {
      context.fillStyle = color;
      context.fillRect((((x - t * 40) % (width * 2)) + width * 2) % (width * 2) - width / 4, y, size, size);
    }
    context.fillStyle = "#000";
    context.fillRect(0, 0, width / 2, height / 8);
    context.fillStyle = "#fff";
    context.font = `${height / 10}px monospace`;
    context.fillText(`t=${t.toFixed(2)}`, 16, height / 10);
  };
  draw();
  const stream = canvas.captureStream(30);
  const audio = new AudioContext();
  await audio.resume();
  const oscillator = audio.createOscillator();
  const destination = audio.createMediaStreamDestination();
  oscillator.connect(destination);
  oscillator.start();
  stream.addTrack(destination.stream.getAudioTracks()[0]);
  const type = ['video/mp4;codecs="avc1.640028,mp4a.40.2"', 'video/mp4;codecs="avc1.640028,opus"', "video/mp4"].find((candidate) => MediaRecorder.isTypeSupported(candidate));
  const recorder = new MediaRecorder(stream, { mimeType: type, videoBitsPerSecond: width < 640 ? 120_000 : 8_000_000 });
  const parts = [];
  recorder.ondataavailable = (event) => parts.push(event.data);
  const timer = setInterval(draw, 1000 / 30);
  recorder.start();
  await new Promise((resolve) => setTimeout(resolve, seconds * 1000));
  await new Promise((resolve) => { recorder.onstop = resolve; recorder.stop(); });
  clearInterval(timer);
  const url = await new Promise((resolve) => { const reader = new FileReader(); reader.onload = () => resolve(reader.result); reader.readAsDataURL(new Blob(parts)); });
  return { type, url };
}, { seconds: Number(seconds), width: Number(width), height: Number(height) });
await browser.close();
const recorded = join(out, `${name}-recorder.mp4`);
writeFileSync(recorded, Buffer.from(result.url.slice(result.url.indexOf("base64,") + 7), "base64"));
console.log(result.type, recorded);
for (const [suffix, preset] of [["h264", "PresetHighestQuality"], ["hevc", "PresetHEVCHighestQuality"]]) {
  const target = join(out, `${name}-${suffix}.mov`);
  execFileSync("/usr/bin/avconvert", ["--source", recorded, "--preset", preset, "--output", target, "--replace"], { stdio: "inherit" });
  console.log(target);
}
