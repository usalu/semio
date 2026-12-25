/** 📏️ Imports one photo of a given size with two small ones and says when all three are in and what the page tells. Usage: bun <this file> --url <site> <width>x<height>:<jpeg quality|png> … */
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { openSession, orbitFrames } from "./📜️journey.mjs";
const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
const folder = join(tmpdir(), "remodel-size-ladder");
mkdirSync(folder, { recursive: true });
for (const wanted of process.argv.filter(value => /^\d+x\d+:/.test(value))) {
  const [size, kind] = wanted.split(":"), [width, height] = size.split("x").map(Number);
  const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
  try {
    const session = await openSession(browser, {}), { page } = session;
    const painted = await page.evaluate(async ({ width, height, kind }) => {
      const canvas = new OffscreenCanvas(width, height), context = canvas.getContext("2d"), image = context.createImageData(width, height);
      const data = image.data;
      for (let y = 0, at = 0; y < height; y++) for (let x = 0; x < width; x++, at += 4) { const noise = Math.random() * 60, base = 90 + 70 * Math.sin(x / 90) * Math.cos(y / 70); data[at] = base + noise; data[at + 1] = base * 0.8 + noise; data[at + 2] = base * 0.6 + noise; data[at + 3] = 255; }
      context.putImageData(image, 0, 0);
      const blob = await canvas.convertToBlob(kind === "png" ? { type: "image/png" } : { type: "image/jpeg", quality: Number(kind) });
      const bytes = new Uint8Array(await blob.arrayBuffer());
      let text = "";
      for (let index = 0; index < bytes.length; index += 0x8000) text += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
      return btoa(text);
    }, { width, height, kind });
    const file = join(folder, `large-${size}.${kind === "png" ? "png" : "jpg"}`), bytes = Buffer.from(painted, "base64");
    writeFileSync(file, bytes);
    await session.show("remodeling.media");
    const count = async () => [...(await session.text()).matchAll(/(\d+) photos?/g)].reduce((sum, match) => sum + Number(match[1]), 0);
    await session.importFiles("Import photos", [file, ...orbitFrames.slice(1, 3)]);
    const started = Date.now();
    let seen = 0;
    while (seen < 3 && Date.now() - started < 45000) { await page.waitForTimeout(400); seen = Math.max(seen, await count()); }
    console.log(`${wanted} ${(bytes.length / 1e6).toFixed(1)} MB: ${seen} of 3 after ${((Date.now() - started) / 1000).toFixed(1)} s${seen < 3 ? ` | ${(await session.text()).split("\n").filter(line => /large|groß|limit|stalled|memory/i.test(line)).join(" ; ").slice(0, 300)}` : ""}`);
  } catch (error) { console.log(`${wanted}: ${String(error.message).slice(0, 200)}`); }
  await browser.close().catch(() => {});
}
