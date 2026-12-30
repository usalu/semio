/** 🖼️ Large pictures, a large document and the image tool on the built note site: `node 🐍️host-media.mjs`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { blocks, canvasSelector, clearNote, deliver, ready, scene, spot, until, url } from "./🐍️journey-lib.mjs";

const shots = join(import.meta.dirname, "🗑️generated", "host", "media");
mkdirSync(shots, { recursive: true });
const results = [];
const check = (label, pass, detail) => {
  results.push(Boolean(pass));
  console.log(`${pass ? "PASS" : "FAIL"} ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)?.slice(0, 300)}`}`);
};
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US" })).newPage();
const faults = [];
page.on("pageerror", (error) => faults.push(String(error).slice(0, 200)));
page.on("console", (message) => message.type() === "error" && faults.push(message.text().slice(0, 220)));
await page.goto(url);
await ready(page);
await clearNote(page);

/** 📷️ Pixels drawn in the page; `exif` adds the orientation a phone held upright records. */
const picture = (options) =>
  page.evaluate(async ({ width, height, type, exif, alpha }) => {
    const canvas = new OffscreenCanvas(width, height);
    const context = canvas.getContext("2d");
    const image = context.createImageData(width, height);
    let seed = 7;
    for (let at = 0; at < image.data.length; at += 4) {
      seed = (seed * 48271) % 2147483647;
      const noise = seed % 70;
      image.data[at] = ((at / 4) % width) / 16 + noise;
      image.data[at + 1] = noise * 3;
      image.data[at + 2] = 110 + noise;
      image.data[at + 3] = alpha && (at / 4) % width < width / 2 ? 0 : 255;
    }
    context.putImageData(image, 0, 0);
    let bytes = new Uint8Array(await (await canvas.convertToBlob({ type, quality: 0.99 })).arrayBuffer());
    if (exif) {
      const tag = [0xff, 0xe1, 0x00, 0x22, 0x45, 0x78, 0x69, 0x66, 0, 0, 0x4d, 0x4d, 0, 0x2a, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0];
      bytes = new Uint8Array([...bytes.slice(0, 2), ...tag, ...bytes.slice(2)]);
    }
    let binary = "";
    for (let at = 0; at < bytes.length; at += 32768) binary += String.fromCharCode(...bytes.subarray(at, at + 32768));
    return { base64: btoa(binary), bytes: bytes.length };
  }, options);
const notice = () => page.evaluate(() => [...document.querySelectorAll("[data-ink-notice] li")].map((line) => line.textContent));
const asset = async (block) => {
  const lanes = (await scene(page)).document;
  const data = lanes.assets?.[block.imageKey]?.data ?? "";
  const size = data ? await page.evaluate((source) => new Promise((resolve) => { const image = new Image(); image.onload = () => resolve([image.naturalWidth, image.naturalHeight]); image.onerror = () => resolve(null); image.src = source; }), data) : null;
  return { characters: data.length, size, mime: data.slice(5, data.indexOf(";")) };
};
const images = async () => (await blocks(page)).filter((block) => block.kind === "image");
const drop = async (file, fraction) => {
  const before = (await blocks(page)).length;
  const started = Date.now();
  await deliver(page, "drop", { files: [file] }, await spot(page, ...fraction));
  await until(page, (now) => now.length > before, 30000);
  await page.waitForTimeout(1500);
  return Date.now() - started;
};

const phone = await picture({ width: 4000, height: 3000, type: "image/jpeg", exif: true });
console.log("jpeg bytes", phone.bytes);
let ms = await drop({ name: "phone.jpg", type: "image/jpeg", base64: phone.base64 }, [0.25, 0.3]);
let made = await images();
check("an 8 MB phone photo becomes an image block", made.length === 1, { ms, notice: await notice(), faults: faults.slice(0, 2) });
if (made[0]) {
  const stored = await asset(made[0]);
  check("it is upright as the phone held it", stored.size && stored.size[1] > stored.size[0] && made[0].height > made[0].width, { stored, block: [made[0].width, made[0].height] });
  check("and small enough to save", stored.characters > 0 && stored.characters <= 180879, stored.characters);
}
check("the person is told it was made smaller", (await notice()).some((line) => /smaller/.test(line)), await notice());
await page.screenshot({ path: join(shots, "jpeg.png") });

const clear = await picture({ width: 1200, height: 900, type: "image/png", alpha: true });
ms = await drop({ name: "clear.png", type: "image/png", base64: clear.base64 }, [0.6, 0.3]);
made = await images();
check("a transparent PNG becomes a second image block", made.length === 2, { ms, bytes: clear.bytes, notice: await notice() });
if (made[1]) {
  const stored = await asset(made[1]);
  check("and stays a PNG", stored.mime === "image/png", stored);
}
await page.screenshot({ path: join(shots, "png.png") });

const before = (await blocks(page)).length;
await deliver(page, "drop", { files: [{ name: "scan.pdf", type: "application/pdf", base64: Buffer.alloc(5_000_000, 65).toString("base64") }] }, await spot(page, 0.5, 0.7));
await page.waitForTimeout(2500);
check("a 5 MB PDF is refused with its name and the allowed size", (await notice()).some((line) => /scan\.pdf is too large\. Files can be up to \d+ KB/.test(line)) && (await blocks(page)).length === before, await notice());
await page.screenshot({ path: join(shots, "pdf.png") });

const chooser = page.waitForEvent("filechooser", { timeout: 15000 });
await page.locator('[data-ink-palette-tool="image"]').click();
await page.locator(canvasSelector).first().click({ position: { x: 700, y: 600 } });
const picked = await chooser.catch(() => null);
check("the image tool opens the file picker", picked);
if (picked) {
  const count = (await images()).length;
  await picked.setFiles({ name: "picked.jpg", mimeType: "image/jpeg", buffer: Buffer.from(phone.base64, "base64") });
  await until(page, (now) => now.filter((block) => block.kind === "image").length > count, 30000);
  check("and the picked photo lands as an image block", (await images()).length === count + 1, await notice());
}
await page.screenshot({ path: join(shots, "tool.png") });

const count = (await images()).length;
await page.waitForTimeout(3000);
await page.reload();
await ready(page);
check("all pictures are still there after a reload", (await images()).length === count, [count, (await images()).length]);
await page.screenshot({ path: join(shots, "reloaded.png") });
check("no faults", faults.length === 0, faults.slice(0, 4));
await browser.close();
console.log(`== ${results.filter(Boolean).length} passed, ${results.filter((pass) => !pass).length} failed`);
