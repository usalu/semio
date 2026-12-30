import { writeFileSync } from "node:fs";
import { Forms, localize, backup, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
test("scroll", async ({ page, browser }, info) => {
  const forms = new Forms(page, "en", info);
  await forms.open();
  const count = Number(process.env.QUESTIONS ?? 2000), pages = Math.ceil(count / 50);
  await forms.restore(backup("large", "Large", { steps: Array.from({ length: pages }, (_, p) => ({ id: `p${p}`, title: `Page ${p + 1}`, blocks: Array.from({ length: 50 }, (_, q) => ({ id: `q${p}-${q}`, label: `Question ${p * 50 + q + 1}`, kind: "text" })) })) } as never));
  await forms.mode("design");
  await page.waitForTimeout(4000);
  console.log("dom", await page.evaluate(() => document.querySelectorAll("*").length));
  const client = await page.context().newCDPSession(page);
  await client.send("Profiler.enable"); await client.send("Profiler.setSamplingInterval", { interval: 500 });
  const before = (await client.send("Performance.enable"), await client.send("Performance.getMetrics"));
  if (process.env.TRACE) await browser.startTracing(page, { path: process.env.TRACE, categories: ["devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-devtools.timeline.invalidationTracking", "disabled-by-default-blink.debug"] });
  await client.send("Profiler.start");
  const frames = await forms.scrollFrames(forms.builder, 60);
  if (process.env.TRACE) await browser.stopTracing();
  const { profile } = await client.send("Profiler.stop");
  const after = await client.send("Performance.getMetrics");
  for (const { name, value } of after.metrics) { const was = before.metrics.find(m => m.name === name)!.value; if (/Duration|Count/.test(name) && value !== was) console.log(name, (value - was).toFixed(3)); }
  const sorted = [...frames].sort((a, b) => a - b); console.log("frames", frames.length, "p50", sorted[sorted.length >> 1], "p95", sorted[Math.floor(sorted.length * .95)], "max", sorted.at(-1));
  writeFileSync(process.env.PROFILE!, JSON.stringify(profile));
});
