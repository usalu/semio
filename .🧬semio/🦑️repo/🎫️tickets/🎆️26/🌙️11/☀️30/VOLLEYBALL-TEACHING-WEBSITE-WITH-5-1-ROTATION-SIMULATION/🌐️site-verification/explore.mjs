import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright-core/index.mjs";
const browser = await chromium.launch({ executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
page.on("console", (m) => m.type() === "error" && console.log("ERR", m.text().slice(0, 200)));
await page.addInitScript(() => localStorage.setItem("semio.volleyball.v2", JSON.stringify({ version: 2, state: { preferences: { language: "en", theme: "system", motion: "system", contrast: "system", textSize: "normal", units: "m", hand: "right", layout: "auto", view: "broadcast", speed: 1, overlap: false }, setup: { discipline: "indoor", role: "S", rotation: 1, serving: false, bestOf: 1 }, session: null } })));
await page.goto("http://localhost:6075/#/simulator");
await page.waitForTimeout(1500);
console.log(await page.$$eval("button", (b) => b.map((x) => x.innerText.trim()).filter(Boolean).join(" | ")));
for (const a of process.argv.slice(2)) { await page.getByRole("button", { name: a }).first().click().catch((e) => console.log("noclick", a)); await page.waitForTimeout(800); console.log(a, "->", await page.$$eval("button", (b) => b.map((x) => x.innerText.trim()).filter(Boolean).join(" | "))); }
await page.screenshot({ path: "../🗑️generated/🌐️integration/explore.png" });
await browser.close();
