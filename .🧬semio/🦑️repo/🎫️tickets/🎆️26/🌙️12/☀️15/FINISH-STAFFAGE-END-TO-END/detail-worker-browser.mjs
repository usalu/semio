import assert from "node:assert/strict";
import { chromium } from "playwright";
const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
const errors = [], workers = [];
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
page.on("worker", worker => { workers.push(worker.url()); });
try {
  await page.goto("http://127.0.0.1:18771/#/humans/person-pushing-bicycle?vp=front&scale=50&clip=park-on-stand&t=0", { timeout: 90000 });
  const figure = "[data-staffage-figure][data-asset=person-pushing-bicycle]";
  await page.locator(figure).first().waitFor({ timeout: 90000 });
  const slider = page.getByRole("slider", { name: "Time", exact: true });
  await slider.waitFor({ timeout: 90000 });
  for (const time of [0, 1, 2.4]) {
    await slider.fill(String(time));
    await page.waitForFunction(({ figure, time }) => Math.abs(Number(document.querySelector(figure)?.getAttribute("data-time")) - time) < 0.001, { figure, time }, { timeout: 90000 });
    console.log("frame", time);
  }
  assert.ok(workers.some(url => url.includes("worker")), JSON.stringify(workers));
  assert.deepEqual(errors, []);
  console.log("workers", JSON.stringify(workers));
} finally { await browser.close(); }
