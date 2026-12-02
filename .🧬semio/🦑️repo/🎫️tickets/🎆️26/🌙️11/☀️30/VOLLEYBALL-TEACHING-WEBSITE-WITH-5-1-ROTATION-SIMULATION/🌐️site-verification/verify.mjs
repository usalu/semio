import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright-core/index.mjs";
const [, , discipline = "indoor", viewport = "desktop", camsArg = "1,2,3,4,5,6,7", ...times] = process.argv;
const vp = viewport === "desktop" ? { width: 1440, height: 900 } : { width: 390, height: 844 };
const names = { 1: "first", 2: "third", 3: "top", 4: "side", 5: "end", 6: "broadcast", 7: "orbit" };
const browser = await chromium.launch({ executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const ctx = await browser.newContext({ viewport: vp, deviceScaleFactor: 1, hasTouch: viewport !== "desktop", isMobile: viewport !== "desktop" });
const page = await ctx.newPage();
page.on("console", (m) => m.type() === "error" && console.log("ERR", m.text().slice(0, 200)));
page.on("console", (m) => m.type() === "log" && console.log("LOG", m.text()));
page.on("pageerror", (e) => console.log("PAGEERR", String(e).slice(0, 200)));
await page.addInitScript((d) => localStorage.setItem("semio.volleyball.v2", JSON.stringify({ version: 2, state: { preferences: { language: "en", theme: "system", motion: "system", contrast: "system", textSize: "normal", units: "m", hand: "right", layout: "auto", view: "broadcast", speed: 0.25, overlap: false }, setup: { discipline: d, role: d === "indoor" ? "S" : "P1", rotation: 1, serving: true, bestOf: 1 }, session: null } })), discipline);
await page.goto("http://localhost:6075/#/simulator");
await page.waitForTimeout(1200);
await page.getByRole("button", { name: "Start simulation" }).click();
await page.waitForTimeout(1500);
await page.getByRole("button", { name: "We win the rally" }).first().click();
await page.waitForFunction(() => !document.body.innerText.includes("Loading the player model"), null, { timeout: 280000 }).catch(() => console.log("load timeout"));
await page.waitForTimeout(800);
await page.getByRole("button", { name: "Pause" }).first().click().catch(() => {});
for (const cam of camsArg.split(",")) {
  await page.locator(`button:has-text("${{ 1: "First", 2: "Third", 3: "Top", 4: "Side", 5: "End line", 6: "Broadcast", 7: "Free" }[cam]}")`).first().click({ timeout: 5000 }).catch((e) => console.log("nocam", cam));
  for (const t of times) {
    await page.evaluate((v) => { const r = document.querySelector("input[type=range]"); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set; set.call(r, String(Number(r.min) + v)); r.dispatchEvent(new Event("input", { bubbles: true })); r.dispatchEvent(new Event("change", { bubbles: true })); }, Number(t));
    await page.waitForTimeout(900);
    await page.screenshot({ path: `../🗑️generated/🌐️integration/${discipline}-${viewport}-${names[cam]}-${t}.png` });
  }
}
console.log("done");
await browser.close();
