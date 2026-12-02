import { boot, cad, names, noticesSeen, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Probe: select the first object, run Duplicate Object then Delete Object from the palette and record every console line, notices, counts and the History panel text.
 * @see ./journey-kit.ts */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, step, settle, eventually } = s, c = cad(page), n = names[language];

  page.on("console", message => { lines.push(`${message.type()}: ${message.text()}`.slice(0, 300)); });
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await eventually(async () => { if (await c.treeCount() === 0) throw new Error("empty"); }, 30_000);
    const base = await c.stableCount();
    for (const [label, command] of [["duplicate", n.duplicate], ["delete", n.delete]] as const) {
      await step(`${label} probe`, async () => {
        const first = c.objectItems().first(); await first.click(); await settle(800);
        const selected = await first.getAttribute("aria-selected"), before = await c.treeCount(), mark = lines.length;
        await c.palette(command);
        await settle(8000);
        const history = await page.evaluate(() => [...document.querySelectorAll("[role=listitem],[role=row],li")].map(e => (e.textContent ?? "").trim().slice(0, 60)).filter(Boolean).slice(0, 12));
        return { base, selected, before, after: await c.treeCount(), notices: await noticesSeen(page), console: lines.slice(mark).filter(l => !/^log: \[(semio|os)-?shell/i.test(l)).slice(-25), history };
      });
    }
  } catch (error) { console.log("PROBE ERROR", String(error).slice(0, 600)); } finally { await s.context.close().catch(() => undefined); }
}
await runJourneys("stage-probe-dup", journey);
