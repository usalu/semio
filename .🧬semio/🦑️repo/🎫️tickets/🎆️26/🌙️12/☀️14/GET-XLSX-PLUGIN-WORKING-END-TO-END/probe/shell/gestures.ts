/** 🎢️ Pulls past the visible edge (handle, fill, plain selection) and the format shortcut around the page preview, in the real browser. Phone and tablet by finger, desktop by mouse. */
export default async (j: any, { touch, width }: any) => {
  const lines: string[] = [], finger = width < 1000, wait = (ms: number) => j.page.waitForTimeout(ms);
  const law = async (name: string, run: () => Promise<string | void>) => { let timer: ReturnType<typeof setTimeout> | undefined; try { lines.push(`PASS ${name} ${(await Promise.race([run(), new Promise<never>((_, refuse) => { timer = setTimeout(() => refuse(new Error("took longer than 40 s")), 40_000); })])) ?? ""}`); } catch (error) { lines.push(`FAIL ${name} ${String(error).slice(0, 300)}`); await j.shot(`FAIL-${name.replace(/\W+/gu, "-")}`); } finally { clearTimeout(timer); } };
  const must = (held: unknown, message: string) => { if (!held) throw new Error(message); };
  const at = () => j.scroller("Data").evaluate((e: Element) => [e.scrollLeft, e.scrollTop].map(Math.round));
  const top = async () => { await j.scroller("Data").evaluate((e: Element) => { e.scrollTop = 0; e.scrollLeft = 0; }); await wait(400); };
  const box = async () => (await j.scroller("Data").boundingBox())!;
  const pull = async (from: readonly [number, number], to: readonly [number, number], hold: number) => {
    const step = async (x: number, y: number) => (finger ? touch("touchMove", x, y) : j.page.mouse.move(x, y));
    if (finger) await touch("touchStart", ...from); else { await j.page.mouse.move(...from); await j.page.mouse.down(); }
    for (let part = 1; part <= 8; part += 1) { await step(from[0] + ((to[0] - from[0]) * part) / 8, from[1] + ((to[1] - from[1]) * part) / 8); await wait(25); }
    await wait(hold); const seen = await at(); if (finger) await touch("touchEnd"); else await j.page.mouse.up(); await wait(700); return seen;
  };
  const pick = async (cell: string) => { const b = (await j.cell("Data", cell).boundingBox())!, [x, y] = [b.x + b.width / 2, b.y + b.height / 2]; if (finger) { await touch("touchStart", x, y); await touch("touchEnd"); } else await j.page.mouse.click(x, y); await wait(900); return [x, y] as const; };
  const middle = async (selector: string) => { const b = (await j.page.locator(selector).last().boundingBox())!; return [b.x + b.width / 2, b.y + b.height / 2] as const; };
  const last = (told: string) => Number(/:[A-Z]+(\d+)/u.exec(told)?.[1] ?? 0);
  const down = async () => { const b = await box(); return [b.x + b.width / 2, finger ? b.y + b.height - 6 : b.y + b.height + 40] as const; };
  if (finger) await law("a selection handle pulled to the lower edge scrolls on and selects", async () => { await top(); await pick("B2"); const seen = await pull(await middle("[data-table-selection-handle]"), await down(), 1_500), told = await j.selection("Data"); must(seen[1] > 200 && last(told) > 18, `${seen} ${told}`); const ended = await at(); await wait(400); const after = await at(); must(after[1] === ended[1], `goes on after the end: ${ended} -> ${after}`); return `${told}, scrolled ${seen[1]} px`; });
  else await law("a selection pulled below the grid scrolls on and selects", async () => { await top(); const from = await pick("B2"), seen = await pull(from, await down(), 1_500), told = await j.selection("Data"); must(seen[1] > 200 && last(told) > 40, `${seen} ${told}`); const ended = await at(); await wait(400); must((await at())[1] === ended[1], "goes on after the end"); return `${told}, scrolled ${seen[1]} px`; });
  if (!finger) await law("a selection pulled past the right edge scrolls sideways, and back to the start past the left one", async () => { await top(); const from = await pick("C3"), b = await box(), seen = await pull(from, [b.x + b.width + 40, from[1]], 1_200), told = await j.selection("Data"); must(seen[0] > 100, `${seen} ${told}`); const back = await pull([b.x + b.width / 2, from[1]], [b.x - 60, from[1]], 2_500); must(back[0] < 5, `back to ${back}`); return `${told}, ${seen[0]} px`; });
  await law("the fill handle pulled past the lower edge fills what was scrolled in", async () => { await top(); await pick("C2"); await j.s.clearNotices(); const seen = await pull(await middle("[data-table-fill-handle]"), await down(), 1_200), told = await j.selection("Data"); must(seen[1] > 100, `${seen} ${told}`); await wait(2_500); await top(); const near = await j.shown("Data", "C5"); must(near === "14" || near === "17", `C5 shows ${near}`); await j.page.keyboard.press("ControlOrMeta+z"); await wait(1_500); must((await j.shown("Data", "C5")) === "50", `undo leaves C5 at ${await j.shown("Data", "C5")}`); return `${told}, scrolled ${seen[1]} px`; });
  if (!finger) {
    const chip = () => j.page.locator('[data-slot="window"]').filter({ has: j.page.locator("[data-cell-grid]") }).locator('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]').first().getAttribute("aria-expanded");
    const focus = () => j.page.evaluate(() => (document.activeElement?.closest('[role="gridcell"]') ? "cell" : (document.activeElement?.id ?? "")));
    await law("Ctrl+1 folds the pane again on Escape and on a click into the grid", async () => {
      await top(); await pick("B4"); await j.page.keyboard.press("ControlOrMeta+1"); await wait(900); must((await focus()).endsWith("number-format"), await focus()); await j.page.keyboard.press("Escape"); await wait(600); must((await chip()) === "false" && (await focus()) === "cell", `${await chip()} ${await focus()}`);
      await j.page.keyboard.press("ControlOrMeta+1"); await wait(900); const b = await box(); await j.page.mouse.click(b.x + 250, b.y + b.height - 60); await wait(700); must((await chip()) === "false" && (await focus()) === "cell", `after the click: ${await chip()} ${await focus()}`); must(/^[A-Z]+\d+$/u.test((await j.selection("Data")).split(" ")[0]), `a press selected ${await j.selection("Data")}`);
    });
    for (const pause of [0, 150, 400, 2_000]) await law(`Ctrl+1 ${pause} ms after "Close preview" is not lost`, async () => {
      await top(); await pick("B4"); await j.page.keyboard.press("ControlOrMeta+p"); const shut = j.page.getByRole("button", { name: "Close preview" }).first(); await shut.waitFor({ timeout: 15_000 }); await wait(500); await shut.click(); if (pause) await wait(pause);
      await j.page.keyboard.press("ControlOrMeta+1"); await wait(1_500); const now = await focus(); must(now.endsWith("number-format"), `focus ${now}`); await j.page.keyboard.press("Escape"); await wait(500); must((await focus()) === "cell", `back at ${await focus()}`);
    });
  }
  return lines.join("\n");
};
