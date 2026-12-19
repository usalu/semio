/** 💧️ Leak probe: 20 round trips between the overview and a quiz page by hash, with a garbage collection and a heap, node and listener reading before and after. Usage: node leak.mjs <mobile|desktop> [label] */
import { open, sleep, save, metrics, gc } from "./lib.mjs";
const [profileName = "desktop", label = "leak"] = process.argv.slice(2);
const s = await open(profileName, { network: false, cpu: 1 });
const { page, cdp } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview] [data-layered-card]", { state: "attached", timeout: 120000 });
await sleep(9000);
const hashes = await page.evaluate(() => [...new Set([...document.querySelectorAll("a[href^='#']")].map((a) => a.getAttribute("href")).filter((h) => h && h.length > 1))].slice(0, 6));
const read = async () => { await gc(cdp); const m = await metrics(cdp); return { heapMB: +(m.JSHeapUsedSize / 1048576).toFixed(2), nodes: m.Nodes, listeners: m.JSEventListeners, docs: m.Documents }; };
const before = await read();
const samples = [];
for (let i = 0; i < 20; i++) {
  await page.evaluate((h) => { location.hash = h; }, hashes[i % hashes.length] ?? "#");
  await sleep(500);
  await page.keyboard.press("Escape");
  await sleep(500);
  if (i % 5 === 4) samples.push(await read());
}
const after = await read();
const out = { label, profile: profileName, hashes, before, samples, after, heapGrowthMB: +(after.heapMB - before.heapMB).toFixed(2) };
save(`${label}-leak-${profileName}.json`, out);
console.log(JSON.stringify(out));
await s.browser.close();
