import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const out = join(import.meta.dirname, "🗑️generated", "video-probe");
const origin = process.argv[2] ?? "http://127.0.0.1:18765";
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1360, height: 840 }, acceptDownloads: true });
page.setDefaultTimeout(30000);
const errors = [];
page.on("pageerror", error => errors.push(error.message));
try {
  await page.goto(`${origin}/#/humans/barista?xd=0.3&xf=12`, { waitUntil: "domcontentloaded" });
  const toggle = page.locator("header").getByRole("button", { name: "Export", exact: true });
  await toggle.waitFor();
  await toggle.click();
  const section = page.locator("[data-section=export]");
  await section.waitFor();
  console.log("Capabilities", await page.evaluate(() => ["video/mp4", "video/mp4;codecs=avc1.42E01E", "video/webm", "video/webm;codecs=vp9"].map(type => [type, MediaRecorder.isTypeSupported(type)])));
  console.log("Export controls", await section.locator("button,select,option,input").evaluateAll(nodes => nodes.map(n => ({ tag: n.tagName, text: n.textContent?.trim(), label: n.getAttribute("aria-label"), value: n.value, disabled: n.disabled }))));
  await writeFile(join(out, "section.txt"), await section.innerText());
  for (const [label, extension] of [["MP4", "mp4"], ["WebM", "webm"]]) {
    try {
      const event = page.waitForEvent("download", { timeout: 90000 });
      await page.getByRole("button", { name: `Export ${label} video`, exact: true }).click();
      const download = await event;
      const path = join(out, `barista.${extension}`);
      await download.saveAs(path);
      const stream = await download.createReadStream();
      const chunks = [];
      for await (const chunk of stream) chunks.push(chunk);
      const bytes = Buffer.concat(chunks);
      const inspector = await browser.newPage();
      const media = await inspector.evaluate(async ({ data, type }) => {
        const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
        const url = URL.createObjectURL(new Blob([bytes], { type }));
        const video = document.createElement("video");
        try {
          return await new Promise(resolve => {
            let frames = 0;
            video.muted = true;
            video.onloadedmetadata = async () => {
              const metadata = { duration: video.duration, width: video.videoWidth, height: video.videoHeight };
              const frame = () => { frames++; video.requestVideoFrameCallback(frame); };
              if (video.requestVideoFrameCallback) video.requestVideoFrameCallback(frame);
              video.onended = () => resolve({ ...metadata, frames });
              await video.play();
            };
            video.onerror = () => resolve({ error: video.error?.message });
            video.src = url;
          });
        } finally { URL.revokeObjectURL(url); }
      }, { data: bytes.toString("base64"), type: `video/${extension}` });
      await inspector.close();
      console.log(label, { name: download.suggestedFilename(), bytes: bytes.length, signature: bytes.subarray(0, 16).toString("hex"), media });
    } catch (error) {
      console.log(label, "FAILED", error.message, "body", (await section.innerText()).slice(-2000));
    }
  }
  console.log("Errors", errors);
} finally {
  await browser.close();
}
