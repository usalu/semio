/** 🔬️ Is a formula over two typed cells computed late, not at all, or only not shown: the cell and the formula bar polled for a minute after Enter, and the
 * cell of the saved file. Usage: `bun probe-sum.ts en|de` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { localized, workbook, type Locale } from "../xlsx-user-workbook.ts";

const locale = process.argv[2] as Locale;
await inBrowser(async (j) => {
  j.page.on("console", (message) => { if (["error", "warning"].includes(message.type()) && !message.text().startsWith("[stallprobe]")) console.log(`[probe] ${locale} console ${message.type()}: ${message.text().slice(0, 500)}`); });
  await j.open(workbook([{ name: "Trip", cells: [{ ref: "E1", value: "start" }] }]), "Trip.xlsx", "Trip", { E1: "start" });
  const read = () => j.cell("Trip", "A3").evaluate((element) => element.querySelector("input")?.value ?? element.textContent ?? "").catch((error) => `unreadable ${String(error).slice(0, 80)}`);
  for (const [reference, text] of [["A1", localized(locale, 2.5)], ["A2", "4"], ["A3", "=A1+A2"]] as const) {
    await j.select("Trip", reference);
    await j.editor("Trip", reference);
    await j.page.keyboard.type(text);
    await j.page.keyboard.press("Enter");
    if (reference !== "A3") await j.page.waitForTimeout(1_500);
  }
  const started = performance.now();
  let last = "?";
  while (performance.now() - started < 60_000) {
    const shown = await read();
    if (shown !== last) console.log(`[probe] ${locale} ${Math.round(performance.now() - started)} ms A3 reads ${JSON.stringify(shown)}`);
    last = shown;
    if (shown === localized(locale, 6.5)) break;
    await j.page.waitForTimeout(100);
  }
  await j.shot("after-formula");
  console.log(`[probe] ${locale} A1 ${JSON.stringify(await j.cell("Trip", "A1").textContent())} A2 ${JSON.stringify(await j.cell("Trip", "A2").textContent())}; notices ${JSON.stringify((await j.s.notices()).slice(-3))}`);
  await j.select("Trip", "A3");
  await j.page.waitForTimeout(2_000);
  console.log(`[probe] ${locale} formula bar of A3 ${JSON.stringify(await j.page.locator("[data-table-formula-bar] input, [data-table-formula-bar] textarea").first().inputValue().catch(() => "unreadable"))}; cell ${JSON.stringify(await read())}`);
})(locale, `sum-${locale}`, join(import.meta.dir, `../🗑️generated/pane/sum-${locale}`)).catch((error) => console.log(`[probe] ${locale} stopped: ${String(error).slice(0, 300)}`));
