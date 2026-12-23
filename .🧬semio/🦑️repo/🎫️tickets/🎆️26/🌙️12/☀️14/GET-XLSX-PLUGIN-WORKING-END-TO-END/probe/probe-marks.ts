/** 🔬️ The shell's `semio.*` performance marks around one number commit, one formula commit, one edit under a SUM and one page scroll: count and summed
 * milliseconds per mark name. Usage: `bun probe-marks.ts rows...` (10 columns). */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

for (const rows of process.argv.slice(2).map(Number)) {
  await inBrowser(async (j) => {
    mkdirSync(join(import.meta.dir, `../🗑️generated/pane/marks-${rows * 10}`), { recursive: true });
    await j.page.addInitScript(() => void ((globalThis as unknown as { __semioGuestTrace: boolean }).__semioGuestTrace = true));
    await j.open(workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]), "Marks.xlsx", "Data", { A1: "0" });
    const measure = async (name: string, act: () => Promise<unknown>) => {
      await j.page.waitForTimeout(3_000);
      await j.page.evaluate(() => performance.clearMarks());
      const started = performance.now();
      await act();
      const shown = performance.now() - started;
      await j.page.waitForTimeout(3_000);
      const marks = await j.page.evaluate(() => performance.getEntriesByType("mark").filter((mark) => mark.name.startsWith("semio.")).map((mark) => ({ name: mark.name, at: mark.startTime, detail: (mark as PerformanceMark).detail as { ms?: number; kind?: string } | null })));
      const totals: Record<string, { count: number; ms: number }> = {};
      for (const mark of marks) {
        const key = mark.detail?.kind ? `${mark.name}(${mark.detail.kind})` : mark.name;
        const held = (totals[key] ??= { count: 0, ms: 0 });
        held.count += 1;
        held.ms += Math.round(mark.detail?.ms ?? 0);
      }
      const first = marks[0]?.at ?? 0;
      writeFileSync(join(import.meta.dir, `../🗑️generated/pane/marks-${rows * 10}/${name.replaceAll(" ", "-")}.json`), JSON.stringify(marks.map((mark) => ({ name: mark.name, at: Math.round((mark.at - first) * 10) / 10, ...mark.detail })), null, 1));
      const steps = new Map<string, { from: number; to: number; count: number; ms: number }>();
      for (const mark of marks) {
        const key = mark.detail?.kind ? `${mark.name}(${mark.detail.kind})` : mark.name;
        const held = steps.get(key) ?? { from: mark.at, to: mark.at, count: 0, ms: 0 };
        steps.set(key, { from: held.from, to: mark.at, count: held.count + 1, ms: held.ms + (mark.detail?.ms ?? 0) });
      }
      console.log(`[probe] ${rows * 10} ${name} steps: ${[...steps].map(([key, step]) => `${key} @${Math.round(step.from - first)}..${Math.round(step.to - first)} x${step.count} ${Math.round(step.ms)}ms`).join(" | ")}`);
      console.log(`[probe] ${rows * 10} ${name}: shown after ${Math.round(shown)} ms, marks span ${marks.length ? Math.round(marks.at(-1)!.at - marks[0]!.at) : 0} ms ${JSON.stringify(totals)}`);
    };
    const enter = async (reference: string, typed: string, shows: Record<string, string>) => {
      await j.select("Data", reference);
      await j.editor("Data", reference);
      await j.page.keyboard.type(typed);
      return async () => {
        await j.page.keyboard.press("Enter");
        await j.expectCells("Data", shows, "marks", 60_000);
      };
    };
    await measure("number commit", await enter("B2", "41", { B2: "41" }));
    await measure("formula commit", await enter("C1", "=SUM(A1:A100)", { C1: "49500" }));
    await measure("edit under a SUM", await enter("A2", "1010", { C1: "50500" }));
    await measure("page scroll", async () => {
      await j.scroller("Data").hover();
      await j.page.mouse.wheel(0, 700);
      await j.page.waitForTimeout(1_500);
    });
  })("en", `marks-${rows * 10}`, join(import.meta.dir, `../🗑️generated/pane/marks-${rows * 10}`)).catch((error) => console.log(`[probe] ${rows * 10} stopped: ${String(error).slice(0, 300)}`));
}
