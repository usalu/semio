/** ⏱️ Opens one PDF several times and prints when each stage of the open began (milliseconds since the click on Open File). */
import { chromium, session } from "./journey-kit.ts";
const [file, runs = "4"] = process.argv.slice(2), browser = await chromium.launch(), pane = await session(browser, "en-US", "stages");
for (let run = 0; run < Number(runs); run += 1) {
  const stages: string[] = [], started = Date.now();
  await pane.page.evaluate(() => { (globalThis as { stageMarks?: string[] }).stageMarks = []; const seen = new Set<string>(); const start = performance.now(); const observe = () => { for (const node of document.querySelectorAll("[role=status],[role=alert],[data-semio-transient-notice]")) { const text = (node.textContent ?? "").trim().slice(0, 90); if (text && !seen.has(text)) { seen.add(text); (globalThis as { stageMarks?: string[] }).stageMarks!.push(`${Math.round(performance.now() - start)} ${text}`); } } }; new MutationObserver(observe).observe(document.body, { subtree: true, childList: true, characterData: true }); });
  const result = await pane.open(file!, 120_000, { progress: (phase, elapsed) => stages.push(`${elapsed} ${phase}`) });
  const marks = await pane.page.evaluate(() => (globalThis as { stageMarks?: string[] }).stageMarks);
  const measures = await pane.page.evaluate(() => performance.getEntriesByType("measure").slice(-400).filter(entry => entry.duration > 40).map(entry => `${Math.round(entry.startTime)}+${Math.round(entry.duration)} ${entry.name}`).slice(-40));
  console.log(JSON.stringify({ run, ms: Date.now() - started, notice: result.notice, stages, marks, measures }, null, 1));
}
await browser.close();
