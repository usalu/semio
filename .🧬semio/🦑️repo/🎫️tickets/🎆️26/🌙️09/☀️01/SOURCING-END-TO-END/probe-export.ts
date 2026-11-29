import { awaitBeacon, dismissIntroduction, session, chromium, url, commandKit } from "./journey-kit.ts";
const lang = (process.argv[2] ?? "en") as "en" | "de";
const browser = await chromium.launch();
const s = await session(browser, lang);
const { page } = s;
page.on("console", m => { if (/reject|refus|fail/i.test(m.text())) console.log("C:", m.text().slice(0, 400)); });
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const k = commandKit(page, s.settle, s.eventually);
await k.commandForm("curationSetCount", { value: 2, objectId: "beam-kvh-c24" });
for (const verb of ["exportArtifactDocument", "saveArtifactFile"] as const) {
  const dl = page.waitForEvent("download", { timeout: 20_000 }).then(d => d.suggestedFilename(), e => "NO DOWNLOAD " + String(e).slice(0, 60));
  await k.open(verb).catch(e => console.log("open fail", verb, String(e).slice(0, 200)));
  console.log(verb, await dl);
}
console.log(s.faults);
await browser.close();
