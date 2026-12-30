/** 🚬️ One fresh profile on a served folder: start page, 2D draws, one drag draws, switch to 3D draws, console errors and no "not available in this trial"; serve on 127.0.0.1:6199. */
import { base, open } from "./matrix-browser.mjs";
const { context, page, errors } = await open();
const report = { unavailable: false };
const note = async () => { report.unavailable ||= /not available in this trial|in diesem Testbetrieb|nicht verfügbar/.test(await page.evaluate(() => document.body.innerText)); };
const shape = async (editor) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async ({ png, editor }) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const [w, h] = editor === "2d" ? [630, 620] : [420, 255];
    const data = editor === "2d" ? context.getImageData(800, 140, w, h).data : context.getImageData(1000, 200, w, h).data;
    let n = 0, x0 = w, x1 = -1, y0 = h, y1 = -1;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (editor === "2d" ? r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10) : r > 75 && r < 200 && Math.abs(r - g) < 14 && Math.abs(g - b) < 14) { n++; const x = (i / 4) % w, y = Math.floor(i / 4 / w); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
    return { n, width: x1 - x0 + 1, height: y1 - y0 + 1 };
  }, { png, editor });
};
const until = async (test, limit) => {
  const started = Date.now();
  while (Date.now() - started < limit) {
    if (await test()) return (Date.now() - started) / 1000;
    await page.waitForTimeout(500);
  }
  return null;
};
try {
  await page.goto(base, { timeout: 30000 });
  await page.waitForTimeout(2000);
  report.start = await page.locator("a[href^='#/']").allTextContents();
  await note();
  await page.getByText("Open Procedural 2D").click();
  await page.getByRole("combobox").first().waitFor({ timeout: 45000 });
  report.drawn2d = await until(async () => (await shape("2d")).n > 1500, 40000);
  await note();
  await page.waitForTimeout(5000);
  await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up();
  report.drawnAfterDrag = await until(async () => {
    const value = await page.evaluate(() => Number(((document.body.innerText + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n")).match(/Width, slider, value ([0-9.]+)/) ?? [])[1]));
    report.value = value;
    const seen = await shape("2d");
    return value !== 30 && seen.height > 4 && Math.abs((seen.width / seen.height) * 11 - 1 - value) <= Math.max(2.5, value * 0.12);
  }, 30000);
  await page.screenshot({ path: "🗑️generated/graft/published-2d.png" });
  await page.mouse.move(1115, 455);
  for (let i = 0; i < 4; i++) { await page.mouse.wheel(0, 200); await page.waitForTimeout(200); }
  await page.waitForTimeout(3000);
  const wheeled = (await shape("2d")).width;
  const fit = page.getByText("Zoom to fit", { exact: true });
  for (const button of await fit.all()) { const box = await button.boundingBox(); if (box && box.x > 795) { await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2); break; } }
  await page.waitForTimeout(3000);
  report.zoomToFit = { wheeled, fitted: (await shape("2d")).width };
  await page.getByText(/All editors/).first().click();
  await page.waitForTimeout(1500);
  await page.getByText("Open Procedural 3D").click();
  await page.getByRole("combobox").first().waitFor({ timeout: 30000 });
  report.drawn3d = await until(async () => (await shape("3d")).n > 1500, 45000);
  await note();
  await page.screenshot({ path: "🗑️generated/graft/published-3d.png" });
} catch (error) {
  report.failure = String(error).slice(0, 300);
  await page.screenshot({ path: "🗑️generated/graft/published-failure.png" }).catch(() => undefined);
}
report.errors = [...new Set(errors.map((e) => e.slice(0, 200)))].slice(0, 6);
await context.close();
console.log(JSON.stringify(report));
