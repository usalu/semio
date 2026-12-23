/** 👁️ What only a picture and a measure show: the preview keeps its buttons above the grid, a selected header hides the cell scrolled beneath it, Escape gives the focus back, cut labels carry their words, the page has a main landmark. */
export default async (j: any) => {
  const lines: string[] = [];
  const law = async (name: string, run: () => Promise<string | void>) => { let timer: ReturnType<typeof setTimeout> | undefined; try { lines.push(`PASS ${name} ${(await Promise.race([run(), new Promise<never>((_, refuse) => { timer = setTimeout(() => refuse(new Error("took longer than 40 s")), 40_000); })])) ?? ""}`); } catch (error) { lines.push(`FAIL ${name} ${String(error).slice(0, 300)}`); await j.shot(`FAIL-${name.replace(/\W+/gu, "-")}`); } finally { clearTimeout(timer); } };
  const must = (held: unknown, message: string) => { if (!held) throw new Error(message); };
  await law("the page has one main landmark", async () => { const found = await j.page.getByRole("main").count(); must(found === 1, `${found}`); });
  await law("a cut tree label tells its words", async () => { const bare = await j.page.locator('[data-slot="tree-label"]').evaluateAll((all: HTMLElement[]) => all.filter((label) => label.scrollWidth > label.clientWidth + 1 && !label.title).map((label) => label.textContent)); must(bare.length === 0, bare.join(" | ")); });
  await law("a selected row header hides what scrolls beneath it", async () => {
    await j.select("Data", "B4"); await j.scroller("Data").evaluate((e: Element) => { e.scrollLeft = 130; }); await j.page.waitForTimeout(500);
    const told = await j.page.locator('[role="rowheader"]').evaluateAll((all: Element[]) => all.map((e) => ({ text: e.textContent!.trim(), color: getComputedStyle(e).backgroundColor, tint: getComputedStyle(e).backgroundImage })).filter((one) => one.text === "4"));
    await j.shot("header"); const color = told[0]?.color ?? "missing"; must(told[0]?.tint !== "none" && !/transparent|rgba\([^)]*, 0(\.\d+)?\)|\/ 0?\.\d+\)/u.test(color), JSON.stringify(told)); return color;
  });
  await law("the page preview keeps its page and its buttons in sight", async () => {
    await j.select("Data", "B4"); await j.page.keyboard.press("ControlOrMeta+p"); const shut = j.page.getByRole("button", { name: "Close preview" }).first(); await shut.waitFor({ timeout: 15_000 }); await j.page.waitForTimeout(900); await j.shot("preview");
    const seen = await shut.evaluate((e: Element) => { const b = e.getBoundingClientRect(); return e.contains(document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2)); });
    const grid = await j.page.getByRole("grid", { name: "Data", exact: true }).first().boundingBox(); must(seen, `Close preview is out of sight, grid ${Math.round(grid.height)} px`); await shut.click(); return `grid ${Math.round(grid.height)} px`;
  });
  await law("Escape after the format shortcut goes back to the cell", async () => {
    await j.select("Data", "B4"); await j.page.waitForTimeout(400); const at = () => j.page.evaluate(() => document.activeElement?.closest('[role="gridcell"]') ? "cell" : document.activeElement?.id ?? "");
    await j.page.keyboard.press("ControlOrMeta+1"); await j.page.waitForTimeout(900); const there = await at(); must(there.endsWith("number-format"), there); await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(400); must((await at()) === "cell", await at());
  });
  return lines.join("\n");
};
