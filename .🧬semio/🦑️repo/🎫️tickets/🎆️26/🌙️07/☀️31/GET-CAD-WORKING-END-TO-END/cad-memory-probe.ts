import { execSync } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { boot, cad, join, out, panelNames, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";

/** 📈️ Cad memory probe (6020): JS heap, wasm memory and renderer RSS after boot and then every 30 s of scripted use (palette, tree selection, canvas hover) for `MINUTES` (default 10); writes `cad-memory-<lang>.json` under `🗑️generated/journey`.
 * Usage: `MINUTES=10 bun cad-memory-probe.ts en`. @see ./journey-kit.ts */

const minutes = Number(process.env.MINUTES ?? 10);
const rssMb = () => {
  try { return execSync("ps -axo rss,command | grep chrome-headless-shell | grep -- '--type=renderer' | grep -v grep | sort -rn | head -3 | awk '{print int($1/1024)}'").toString().trim().split("\n").map(Number); } catch { return []; }
};
async function sample(page: Page, label: string) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Performance.enable");
  const m = Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map(x => [x.name, x.value]));
  const web = await page.evaluate(async () => {
    const tracked = (window as unknown as { __wasmMemories?: WebAssembly.Memory[] }).__wasmMemories ?? [];
    const memories = tracked.map(memory => Math.round(memory.buffer.byteLength / 1048576));
    const perf = (performance as unknown as { memory?: { usedJSHeapSize: number } }).memory;
    let agent: number | null = null;
    try { agent = (await (performance as unknown as { measureUserAgentSpecificMemory?: () => Promise<{ bytes: number }> }).measureUserAgentSpecificMemory?.())?.bytes ?? null; } catch { agent = null; }
    return { perfUsedMb: perf ? Math.round(perf.usedJSHeapSize / 1048576) : null, agentMb: agent === null ? null : Math.round(agent / 1048576), memories };
  });
  await cdp.detach();
  const row = { label, at: new Date().toISOString(), jsUsedMb: Math.round(m.JSHeapUsedSize / 1048576), jsTotalMb: Math.round(m.JSHeapTotalSize / 1048576), nodes: m.Nodes, ...web, rendererRssMbAllBrowsers: rssMb() };
  console.log("MEM", JSON.stringify(row));
  return row;
}
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, settle } = s; const c = cad(page); const rows: unknown[] = [];
  await s.context.addInitScript(() => {
    const store: WebAssembly.Memory[] = [];
    (window as unknown as { __wasmMemories: WebAssembly.Memory[] }).__wasmMemories = store;
    const Original = WebAssembly.Memory;
    (WebAssembly as unknown as { Memory: unknown }).Memory = new Proxy(Original, { construct(target, args, newTarget) { const memory = Reflect.construct(target, args, newTarget) as WebAssembly.Memory; store.push(memory); return memory; } });
  });
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    rows.push(await sample(page, "after-boot"));
    const deadline = Date.now() + minutes * 60_000; let i = 0;
    while (Date.now() < deadline) {
      i += 1;
      for (const round of [0, 1, 2]) {
        const items = c.objectItems(); const count = await items.count();
        if (count > 0) await items.nth((i * 3 + round) % count).click().catch(() => undefined);
        await page.mouse.move(300 + round * 150, 300 + (i % 5) * 40, { steps: 8 });
        await settle(1200);
      }
      await c.palette(language === "en" ? "Set Projection" : "Projektion festlegen").catch(() => undefined);
      await page.keyboard.press("Escape");
      await settle(15_000);
      rows.push(await sample(page, `use-${i}`));
    }
    rows.push(await sample(page, "end"));
  } finally {
    await writeFile(join(out, `cad-memory-${language}.json`), JSON.stringify(rows, null, 2));
    await s.context.close();
  }
}
await runJourneys("cad-memory-probe", journey);
