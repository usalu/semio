/** 🔬️ How long a forward chain takes: opening, and from editing its seed until the head shows the new value. Usage: `bun probe-chain.ts links...` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { workbook, type Cell } from "../xlsx-user-workbook.ts";

for (const links of process.argv.slice(2).map(Number)) {
  await inBrowser(async (j) => {
    const cells: Cell[] = Array.from({ length: links }, (_, index) => ({ ref: `A${index + 1}`, formula: index + 1 === links ? "$B$1" : `A${index + 2}+1` }));
    const opening = performance.now();
    await j.open(workbook([{ name: "Chain", cells: [...cells, { ref: "B1", value: 1 }] }]), "Chain.xlsx", "Chain", { A1: String(links), B1: "1" });
    console.log(`[probe] chain ${links}: opened with computed head after ${Math.round(performance.now() - opening)} ms`);
    await j.select("Chain", "B1");
    await j.editor("Chain", "B1");
    await j.page.keyboard.type("5");
    const started = performance.now();
    await j.page.keyboard.press("Enter");
    await j.expectCells("Chain", { A1: String(links + 4) }, "the chain head", 600_000);
    console.log(`[probe] chain ${links}: head shown ${Math.round(performance.now() - started)} ms after Enter; notices ${JSON.stringify((await j.s.notices()).slice(-3))}`);
  })("en", `chain-${links}`, join(import.meta.dir, `../🗑️generated/pane/chain-${links}`)).catch((error) => console.log(`[probe] chain ${links} stopped: ${String(error).slice(0, 300)}`));
}
