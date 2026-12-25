/** 🔬️ How long the column's filter panel takes to show its values after its button: three openings, with the console lines of the time. Usage: `bun probe-filter-time.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

await inBrowser(async (j) => {
  let from = 0;
  j.page.on("console", (message) => { const text = message.text(); if (from && !/stallprobe|noteShellCommand|interactionHover/u.test(text) && (message.type() === "error" || message.type() === "warning" || /refus|fault|stall/iu.test(text))) console.log(`[probe] +${Math.round(performance.now() - from)} ${message.type()} ${text.slice(0, 300)}`); });
  await j.page.addInitScript(() => void ((globalThis as unknown as { __semioGuestTrace: boolean }).__semioGuestTrace = true));
  await j.open(workbook([{ name: "Sales", cells: rowCells([["name", "amount"], ["a", 40], ["b", 30], ["c", 20], ["d", 10]]) }]), "Sales.xlsx", "Sales", { A2: "a" });
  await j.select("Sales", "A1");
  await j.press("filter");
  await j.page.waitForTimeout(5_000);
  const values = j.page.locator('[data-ui-node-key^="xlsx-data-value-"]');
  for (let round = 1; round <= 3; round += 1) {
    await j.page.evaluate(() => performance.clearMarks());
    from = performance.now();
    await j.cell("Sales", "A1").locator("[data-table-filter]").click({ timeout: 30_000 });
    const shown = await values.first().waitFor({ timeout: 90_000 }).then(() => true, () => false);
    console.log(`[probe] opening ${round}: ${shown ? `values after ${Math.round(performance.now() - from)} ms` : "no values within 90 s"}; values ${await values.count()}`);
    await j.shot(`opening-${round}`);
    const marks = await j.page.evaluate(() => performance.getEntriesByType("mark").filter((mark) => mark.name.startsWith("semio.")).map((mark) => ({ name: mark.name, at: mark.startTime, detail: (mark as PerformanceMark).detail as Record<string, unknown> | null })));
    const first = marks[0]?.at ?? 0;
    const lines: string[] = [];
    for (const mark of marks) {
      const text = `${mark.name.slice(6)} ${JSON.stringify(mark.detail ?? {}).slice(0, 150)}`;
      const key = text.replace(/\d+(\.\d+)?/g, "n");
      if (lines.at(-1)?.includes(`|${key}`)) continue;
      lines.push(`@${Math.round(mark.at - first)} ${text} |${key}`);
    }
    console.log(`[probe] opening ${round} marks ${marks.length}, last at ${Math.round((marks.at(-1)?.at ?? first) - first)} ms:`);
    for (const line of lines.slice(0, 40)) console.log(`[probe]   ${line.split(" |")[0]}`);
    await j.page.keyboard.press("Escape");
    await j.page.waitForTimeout(5_000);
    console.log(`[probe] after Escape: values ${await values.count()}`);
  }
})("en", "filter-time", join(import.meta.dir, "../🗑️generated/pane/filter-time")).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
