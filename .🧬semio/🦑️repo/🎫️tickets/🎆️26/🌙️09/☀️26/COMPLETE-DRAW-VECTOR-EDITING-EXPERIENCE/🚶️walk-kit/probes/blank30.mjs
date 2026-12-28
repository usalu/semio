/** 🔁️ Chooses Blank Drawing right after ready on fresh profiles and counts the refused switches. */
import { createRequire } from "node:module";
const { chromium } = createRequire("/Users/ueli/Documents/semio/package.json")("playwright");
const [origin = "http://localhost:6070", runs = "30"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
let failed = 0, worded = 0;
for (let run = Number(process.argv[4] ?? 1); run <= Number(runs); run++) {
  const context = await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 } }), page = await context.newPage(), errors = [];
  page.on("console", message => { if (/setActiveExample|refused|trapped/.test(message.text())) errors.push(message.text().slice(0, 220)); });
  try {
    await page.goto(`${origin}/?plugin=draw`, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 120000 });
    const sentences = () => page.locator('[role="alert"],[role="status"]:not([data-semio-announcer])').allInnerTexts().then(list => list.map(text => text.replace(/\s+/g, " ").trim()).filter(text => text && !/^(Nothing selected|local only|Opening example)/.test(text)));
    const said = new Set(), ready = Date.now(), nav = page.locator('[id="playground.navbar.fixture"]').first();
    await nav.click();
    await page.getByRole("option", { name: "Blank Drawing", exact: true }).click();
    const chose = Date.now() - ready;
    for (let turn = 0; turn < 32; turn++) { await page.waitForTimeout(250); for (const text of await sentences()) said.add(text); }
    const shown = (await nav.innerText()).trim().split("\n")[0], opened = shown === "Blank Drawing" && !errors.some(text => /setActiveExample/.test(text));
    if (!opened) { failed++; if (said.size) worded++; }
    console.log(`[blank30] run ${run}: chose +${chose} ms after ready, opened ${opened}, sentence ${said.size ? JSON.stringify([...said].join(" | ").slice(0, 200)) : "none"}, navbar "${shown}"${errors.length ? `, ${errors[0]}` : ""}`);
  } catch (error) { console.log(`[blank30] run ${run}: ${String(error.message).split("\n")[0]}`); }
  await context.close();
}
console.log(`[blank30] ${failed} of ${runs} did not open (${worded} of them with a sentence)`);
await browser.close();
