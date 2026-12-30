/** 🔬️ Profiles the main thread of a cold start of the published bundle and lists its long tasks and hottest functions. Usage: bun start-profile.mjs <origin> [seconds] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, seconds = "20"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } })).newPage();
const cdp = await page.context().newCDPSession(page);
await cdp.send("Profiler.enable");
await cdp.send("Profiler.setSamplingInterval", { interval: 1000 });
await cdp.send("Profiler.start");
await page.addInitScript(() => new PerformanceObserver(list => { for (const task of list.getEntries()) if (task.duration > 100) console.log(`PROBE long ${Math.round(task.startTime)} ${Math.round(task.duration)}`); }).observe({ type: "longtask", buffered: true }));
page.on("console", message => { if (message.text().startsWith("PROBE") || message.text().includes("not-calm")) console.log(message.text()); });
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 120_000 });
console.log("drawing shown", Math.round(await page.evaluate(() => performance.now())));
await page.waitForTimeout(Number(seconds) * 1000);
const { profile } = await cdp.send("Profiler.stop");
const byId = new Map(profile.nodes.map(node => [node.id, node])), parent = new Map();
for (const node of profile.nodes) for (const child of node.children ?? []) parent.set(child, node.id);
const name = node => `${node.callFrame.functionName || "(anon)"} ${node.callFrame.url.split("/").pop()}:${node.callFrame.lineNumber}:${node.callFrame.columnNumber}`;
const self = new Map(), total = new Map(), stacks = new Map();
profile.samples.forEach((id, index) => {
  const spent = profile.timeDeltas[index] / 1000, node = byId.get(id);
  if (["(idle)", "(program)"].includes(node.callFrame.functionName)) { self.set(node.callFrame.functionName, (self.get(node.callFrame.functionName) ?? 0) + spent); return; }
  self.set(name(node), (self.get(name(node)) ?? 0) + spent);
  const chain = [];
  for (let at = id; at; at = parent.get(at)) chain.push(name(byId.get(at)));
  for (const frame of new Set(chain)) total.set(frame, (total.get(frame) ?? 0) + spent);
  const key = chain.slice(0, 14).join(" < ");
  stacks.set(key, (stacks.get(key) ?? 0) + spent);
});
for (const [title, map, count] of [["self", self, 35], ["total", total, 60], ["stacks", stacks, 12]]) {
  console.log(`== ${title}`);
  for (const [key, spent] of [...map].sort((a, b) => b[1] - a[1]).slice(0, count)) console.log(Math.round(spent), key);
}
await browser.close();
