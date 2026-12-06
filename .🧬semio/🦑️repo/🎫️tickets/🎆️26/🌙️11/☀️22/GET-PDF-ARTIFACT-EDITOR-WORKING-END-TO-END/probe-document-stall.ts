import { fixtures as fx, runSteps, session, verdicts, out } from "./journey-kit.ts";
import { join } from "node:path";
import { writeFile } from "node:fs/promises";

/** 🔬️ Drives repeated document edits in en and, on the first command-stall warning, samples the page with the CDP profiler. */
async function stall(browser: import("playwright").Browser) {
  const pane = await session(browser, "en-US", "probe-stall");
  const opened = await pane.open(join(fx, "doc.pdf"));
  verdicts.push({ step: "open", pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
  let stalled = false;
  pane.page.on("console", message => { if (/command stalled/u.test(message.text())) stalled = true; });
  const items = ["creator", "producer", "keywords", "subject", "creator", "producer", "keywords", "subject"];
  for (let round = 0; round < 6 && !stalled; round++) for (const field of items) {
    if (stalled) break;
    const started = Date.now();
    const result = await pane.act("set-info-field", { object: field, text: `v${round}${field}` });
    console.log(`round ${round} ${field} ${Date.now() - started}ms covered=${result.covered} stalled=${stalled}`);
    await pane.page.waitForTimeout(500);
  }
  await pane.page.evaluate(() => performance.clearMeasures());
  await pane.page.waitForTimeout(3000);
  const measures = await pane.page.evaluate(() => { const counts: Record<string, { n: number; ms: number; detail?: unknown }> = {}; for (const entry of performance.getEntriesByType("measure")) { const key = entry.name.replace(/\d+/gu, "#"); const slot = counts[key] ??= { n: 0, ms: 0, detail: (entry as PerformanceMeasure).detail }; slot.n++; slot.ms += entry.duration; } return counts; });
  verdicts.push({ step: "measures", pass: true, evidence: measures as Record<string, unknown> });
  const cdp = await pane.page.context().newCDPSession(pane.page);
  await cdp.send("Profiler.enable");
  await cdp.send("Profiler.start");
  await pane.page.waitForTimeout(4000);
  const { profile } = await cdp.send("Profiler.stop");
  await writeFile(join(out, "stall.cpuprofile"), JSON.stringify(profile));
  const self = new Map<string, number>();
  const byId = new Map(profile.nodes.map((node: any) => [node.id, node]));
  const dt = profile.timeDeltas as number[];
  profile.samples.forEach((id: number, index: number) => { const node: any = byId.get(id); const key = `${node.callFrame.functionName || "?"} ${node.callFrame.url.split("/").slice(-2).join("/")}:${node.callFrame.lineNumber}`; self.set(key, (self.get(key) ?? 0) + (dt[index] ?? 0)); });
  const top = [...self].sort((a, b) => b[1] - a[1]).slice(0, 25).map(([key, us]) => `${(us / 1000).toFixed(0)}ms ${key}`);
  verdicts.push({ step: "profile", pass: true, evidence: { stalled, top } });
}
await runSteps(["stall"], { stall });
