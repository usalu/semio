/** 🩺️ Imports one noise photo over 30 MB and five small ones with guest diagnostics on and records the reactor's more-work sources and gate while nothing touches the page. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { ensureServer, openSession, orbitFrames } from "./📜️journey.mjs";

const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
mkdirSync(new URL("../🗑️generated/large-import-probe/", import.meta.url), { recursive: true });
const stop = await ensureServer();
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
const lines = [];
const started = Date.now();
const at = () => ((Date.now() - started) / 1000).toFixed(1);
try {
  const traced = { newContext: async options => { const context = await browser.newContext(options); await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1")); return context; } };
  const session = await openSession(traced);
  let seen = 0;
  session.page.on("console", message => {
    const text = message.text().replace(/patches=\[.*?\] pending=\[/, "pending=[");
    if (!text.includes("[TRACE]")) return void lines.push(`${at()} ${message.type()} ${text.slice(0, 1500)}`);
    seen += 1;
    if (Date.now() - started > 30000 && seen % 997 < 40) lines.push(`${at()} ${text.slice(0, 2500)}`);
  });
  session.page.on("worker", worker => worker.on?.("console", message => lines.push(`${at()} worker ${message.text().slice(0, 700)}`)));
  const painted = await session.page.evaluate(async () => {
    const canvas = document.createElement("canvas");
    canvas.width = 3700; canvas.height = 3000;
    const context = canvas.getContext("2d"), image = context.createImageData(3700, 3000);
    const words = new Uint32Array(image.data.buffer);
    for (let index = 0; index < words.length; index++) words[index] = (Math.random() * 0x1000000) | 0xff000000;
    context.putImageData(image, 0, 0);
    return canvas.toDataURL("image/png").split(",")[1];
  });
  const large = new URL("../🗑️generated/large-import-probe/large-00.png", import.meta.url).pathname;
  const file = decodeURIComponent(large);
  writeFileSync(file, Buffer.from(painted, "base64"));
  await session.show("remodeling.media");
  lines.push(`${at()} PROBE import start bytes=${readFileSync(file).length}`);
  await session.importFiles("Import photos", [file, ...orbitFrames.slice(1, 6)]);
  await session.page.waitForTimeout(40000);
  lines.push(`${at()} PROBE quiet end`);
  await session.healthy().catch(error => lines.push(`${at()} PROBE unhealthy ${error.message}`));
  lines.push(`${at()} PROBE photos=${session.marks.photos ?? 0}`);
  await session.page.waitForTimeout(3000);
  await session.healthy().catch(() => {});
  lines.push(`${at()} PROBE after a read and 20 s photos=${session.marks.photos ?? 0}`);
  for (const row of session.console) lines.push(`${row.at.toFixed(1)} session ${row.kind} ${row.text.slice(0, 700)}`);
} catch (error) {
  lines.push(`${at()} PROBE failed ${error.stack}`);
} finally {
  writeFileSync(new URL("../🗑️generated/large-import-probe/probe.log", import.meta.url), lines.join("\n"));
  await browser.close();
  stop();
}
