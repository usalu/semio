/** 🗂️ Opens every PDF of a folder in one page after another and records the notice, the time and the refusal reason per file (JSON lines in the output folder). */
import { appendFile, readdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, out, session } from "./journey-kit.ts";
const [folder, bound = "90000"] = process.argv.slice(2), files = (await readdir(folder!)).filter(name => name.endsWith(".pdf")).sort();
for (const name of files) {
  const browser = await chromium.launch(), reasons: string[] = [], limits: string[] = [], started = Date.now();
  let row: Record<string, unknown>;
  try {
    const pane = await session(browser, "en-US", `corpus-${name.slice(0, -4)}`);
    pane.page.on("console", message => { const text = message.text(), reason = /"message":"([^"]+)"/u.exec(text)?.[1]; if (reason) reasons.push(reason); if (/WorkLimit|quarantine/u.test(text)) limits.push(text.slice(0, 4000)); });
    const begun = Date.now(), result = await pane.open(join(folder!, name), Number(bound)) as { notice?: string };
    if (!/file-opened/u.test(result.notice ?? "")) {
      await pane.page.screenshot({ path: join(out, `${name}.png`) }).catch(() => undefined);
      const state = await pane.page.evaluate(() => ({ text: document.body.innerText.slice(0, 3000), measures: performance.getEntriesByType("measure").slice(-300).map(entry => `${Math.round(entry.startTime)}+${Math.round(entry.duration)} ${entry.name} ${JSON.stringify((entry as PerformanceMeasure).detail ?? null).slice(0, 200)}`), now: Math.round(performance.now()) })).catch(error => ({ error: String(error) }));
      await writeFile(join(out, `${name}.state.json`), JSON.stringify(state, null, 1));
    }
    row = { name, ok: /file-opened/u.test(result.notice ?? ""), ms: Date.now() - begun, notice: result.notice, reasons: [...new Set(reasons)], limits };
  } catch (error) { row = { name, ok: false, ms: Date.now() - started, error: String(error).slice(0, 200), reasons: [...new Set(reasons)] }; }
  await browser.close().catch(() => undefined);
  await appendFile(join(out, "corpus.jsonl"), JSON.stringify(row) + "\n");
  console.log(row.ok ? "PASS" : "FAIL", name, row.ms, reasons.join(" | ").slice(0, 200) || row.notice || row.error);
}
