import { boot, cad, names, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Probe: lists the palette rows for "Wall", the tabpanel and canvas accessible names of the live DOM, then clicks the Catalogue row Wall and records what changes.
 * @see ./journey-kit.ts */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, step, settle, eventually } = s, c = cad(page), n = names[language];
  page.on("crash", () => console.log("PAGE CRASH")); page.on("close", () => console.log("PAGE CLOSE"));
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await eventually(async () => { if (await c.treeCount() === 0) throw new Error("empty"); }, 30_000);
    await step("palette rows and panels", async () => {
      await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15_000 });
      await page.keyboard.type(language === "en" ? "Wall" : "Wand"); await settle(1500);
      const rows = await page.getByRole("option").evaluateAll(r => r.map(x => `${x.getAttribute("data-command-item-id")}|${(x.textContent ?? "").slice(0, 50)}`).slice(0, 15));
      await page.keyboard.press("Escape");
      const panels = await page.getByRole("tabpanel").evaluateAll(r => r.map(x => `${x.getAttribute("aria-label") ?? x.getAttribute("aria-labelledby")}|canvas=${x.querySelectorAll("canvas").length}`));
      const canvases = await page.locator("canvas").evaluateAll(r => r.map(x => { const b = x.getBoundingClientRect(); return `${Math.round(b.x)},${Math.round(b.y)} ${Math.round(b.width)}x${Math.round(b.height)}`; }));
      return { rows, panels, canvases };
    });
  } catch (error) { console.log("PROBE ERROR", String(error).slice(0, 600)); } finally { await s.context.close().catch(() => undefined); }
}
await runJourneys("stage-probe-construct", journey);
