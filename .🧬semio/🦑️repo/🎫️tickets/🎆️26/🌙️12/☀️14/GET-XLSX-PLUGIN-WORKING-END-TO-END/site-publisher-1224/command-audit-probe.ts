/** 🩺️ Is a command's effect drawn when it happens, or only at the next input? Samples the grid after a command, after an idle key press, after undo, and asks the saved file.
 * @see ./command-audit.ts */
import { help } from "./command-audit-cases.ts";
import { differences, type Audit } from "./command-audit-kit.ts";

const { orders } = help;
const data = (cells: string) => cells.split("\n").map((line) => line.split("\u0001")[0]! + (line.includes("\u0001700") ? "*" : "")).join("\n");
const watch = async (a: Audit, from: string, ms: number) => {
  const started = performance.now();
  while (performance.now() - started < ms) {
    const now = data((await a.look()).cells);
    if (now !== from) return { ms: Math.round(performance.now() - started), now };
    await a.page.waitForTimeout(100);
  }
  return { ms: null, now: from };
};
const column = (cells: string) => cells.split("\n").filter((line) => /^Orders![1-9]:0=/.test(line)).map((line) => line.split("=")[1]).join(",");
const rows = async (a: Audit, file: string) => {
  a.saved.push({ id: "file A2 is still apple", expression: "o['A2'].value=='apple' and o['A3'].value=='pear'" });
  await a.save(file);
};

export const probe = (id: string, select: string) => orders(async (a) => {
  const { page, j } = a;
  await j.select("Orders", select);
  const start = data((await a.look()).cells);
  const report = (name: string, found: { ms: number | null; now: string }, from: string) => a.write({ id: "probe", name: `${id}: ${name}`, ms: found.ms, difference: differences(from, found.now, 3), columnA: column(found.now), notices: undefined });
  await a.invoke({ id }, await a.look());
  await a.closePalette();
  const first = await watch(a, start, 12_000);
  await page.waitForTimeout(1_500);
  const settled = data((await a.look()).cells);
  report("after the command, waiting only", { ms: first.ms, now: settled }, start);
  await j.shot(`probe-${id}-1`);
  await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(3_000);
  const moved = data((await a.look()).cells);
  report("after one arrow key", { ms: moved === settled ? null : 0, now: moved }, settled);
  await rows(a, `probe-${id}-done.xlsx`);
  await j.select("Orders", select);
  const before = data((await a.look()).cells);
  await j.undo();
  const back = await watch(a, before, 10_000);
  await page.waitForTimeout(1_500);
  report("after undo, waiting only", { ms: back.ms, now: data((await a.look()).cells) }, before);
  const idle = data((await a.look()).cells);
  await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(3_000);
  report("after undo and an arrow key", { ms: null, now: data((await a.look()).cells) }, idle);
  await a.write({ id: "probe", name: `${id}: notices`, all: (await a.notices()).slice(-6), faults: a.j.s.faults.slice(-4) });
  await rows(a, `probe-${id}-undone.xlsx`);
});
/** 🔁️ Which gesture makes a stale grid repaint, per route of the same command, and how long Save File takes five times in a row. */
const repaint = orders(async (a) => {
  const { page, j } = a;
  const text = async () => data((await a.look()).cells).split("\n").filter((line) => /^Orders!(2|11):/.test(line)).join("|").replace(/Orders!/g, "").slice(0, 200);
  const routes: [string, () => Promise<unknown>][] = [
    ["insert rows by shortcut", () => j.press("insertRows")],
    ["delete rows by shortcut", () => j.press("deleteRows")],
    ["sort Z to A by toolbar button", () => page.locator('[id^="xlsx-format/"][id$="/sort-descending"]').first().click({ timeout: 8_000 })],
    ["sort A to Z by panel", async () => { await a.invoke({ id: "sort-ascending" }); await a.closePalette(); }],
    ["delete rows by panel", async () => { await a.invoke({ id: "delete-rows" }); await a.closePalette(); }],
    ["typing into A3", () => j.type("Orders", "A3", "typed").catch(() => undefined)],
    ["undo by shortcut", () => j.undo()],
    ["redo by shortcut", () => j.redo()],
    ["undo by toolbar", () => page.locator('[id^="xlsx-format/"][id$="/undo"]').first().click({ timeout: 8_000 })],
  ];
  for (const [name, act] of routes) {
    await j.select("Orders", "A3").catch(() => undefined);
    const start = data((await a.look()).cells);
    const row: Record<string, unknown> = { id: "repaint", name };
    try {
      await act();
      const seen = await watch(a, start, 9_000);
      row.ms = seen.ms;
      if (seen.ms === null) {
        for (const [gesture, run] of [
          ["arrow key", () => page.keyboard.press("ArrowDown")],
          ["click on another cell", () => j.click("Orders", "H20")],
          ["name box jump", () => j.select("Orders", "J30")],
          ["scroll away and back", async () => { await j.scroller("Orders").evaluate((e) => { e.scrollTop = 2000; }); await page.waitForTimeout(800); await j.scroller("Orders").evaluate((e) => { e.scrollTop = 0; }); }],
        ] as [string, () => Promise<unknown>][]) {
          const before = data((await a.look()).cells).replace(/active/g, "");
          await run().catch(() => undefined);
          await page.waitForTimeout(1_500);
          const after = data((await a.look()).cells);
          if (after !== before && differences(before, after)) { row.repaintedBy = gesture; row.difference = differences(before, after, 2); break; }
        }
      }
      row.rows = await text();
    } catch (error) {
      row.error = String(error).slice(0, 200);
    }
    row.notices = (await a.notices()).slice(-1);
    a.write(row);
  }
  for (const [name, id, key] of [["find panel from the search", "find-open", "xlsx-find-query"], ["note panel from the search", "note-edit", "xlsx-note-set-text"], ["conditional panel from the search", "rules-conditional", "xlsx-rules-value1"]] as const) {
    await a.tidy();
    await j.select("Orders", "A2").catch(() => undefined);
    const field = page.locator(`[data-ui-node-key^="${key}"], [id$="/${key}"]`).locator("visible=true").first();
    const row: Record<string, unknown> = { id: "repaint", name };
    try {
      const started = await a.invoke({ id });
      const came = await field.waitFor({ timeout: 10_000 }).then(() => true, () => false);
      row.ms = came ? Math.round(performance.now() - started) : null;
      if (!came) {
        await j.shot(`no-${id}`);
        await page.keyboard.press("ArrowDown");
        row.drawnOnlyAfterKey = await field.waitFor({ timeout: 5_000 }).then(() => true, () => false);
      }
    } catch (error) {
      row.error = String(error).slice(0, 200);
    }
    row.notices = (await a.notices()).slice(-1);
    a.write(row);
  }
  for (let at = 1; at <= 3; at += 1) await a.save(`repaint-save-${at}.xlsx`);
  await j.type("Orders", "H2", "x").catch(() => undefined);
  a.write({ id: "banner", name: "storage banner after edits and saves", text: await page.evaluate(() => (document.body.innerText.match(/(Not saved yet|Saved on|All changes|Nicht gespeichert)[^\n]*/g) ?? []).join(" / ")) });
});

/** ⏱️ Save File after nothing, after a typed cell and after a command; then an entry typed over a grid that has not repainted: is it applied, does Save File still work, does a reload keep it. */
const saving = orders(async (a) => {
  const { page, j } = a;
  const banner = () => page.evaluate(() => (document.body.innerText.match(/(Not saved yet|Saved |All changes|Saving)[^\n]*/g) ?? []).join(" / ").slice(0, 200));
  const timed = async (name: string) => {
    await a.save(`${name}.xlsx`);
    a.write({ id: "banner", name, banner: await banner() });
  };
  await timed("save untouched");
  await timed("save untouched again");
  await j.type("Orders", "H2", "typed");
  await page.waitForTimeout(3_000);
  await timed("save after typing");
  await j.select("Orders", "A2");
  await j.press("bold");
  await page.waitForTimeout(3_000);
  await timed("save after bold");
  await j.select("Orders", "A3");
  await j.press("insertRows");
  await page.waitForTimeout(3_000);
  await timed("save after insert rows");
  await timed("save after insert rows again");
  await j.select("Orders", "A4");
  await j.press("deleteRows");
  await page.waitForTimeout(1_000);
  a.write({ id: "probe", name: "A4 one second after delete rows", text: await j.shown("Orders", "A4") });
  await j.select("Orders", "A5");
  await page.keyboard.type("lost?");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(5_000);
  await j.shot("entry-after-command");
  a.write({ id: "probe", name: "entry typed right after delete rows", A4: await j.shown("Orders", "A4"), A5: await j.shown("Orders", "A5"), notices: (await a.notices()).slice(-3) });
  await timed("save after stale entry");
  await page.waitForTimeout(2_000);
  await page.reload();
  const came = await j.grid("Orders").waitFor({ timeout: 60_000 }).then(() => true, () => false);
  await j.shot("after-reload");
  a.write({ id: "probe", name: "after reload", gridReturns: came, H2: came ? await j.shown("Orders", "H2") : null, A5: came ? await j.shown("Orders", "A5") : null, body: came ? undefined : (await page.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 300) });
});

/** 🧨️ The smallest way to a refused entry: a command from the panel, then typing into a cell the grid has not repainted; then is Save File still alive. */
const stale = orders(async (a) => {
  const { page, j } = a;
  await j.select("Orders", "B2");
  await a.invoke({ id: "sort-descending" }, await a.look());
  await a.closePalette();
  await page.waitForTimeout(8_000);
  await j.shot("stale-1-after-sort");
  a.write({ id: "probe", name: "A3 eight seconds after Sort Z to A from the panel", text: await j.shown("Orders", "A3"), expected: "plum" });
  await j.click("Orders", "A3");
  await page.waitForTimeout(1_000);
  a.write({ id: "probe", name: "A3 after clicking it", text: await j.shown("Orders", "A3") });
  await page.keyboard.type("typed");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(6_000);
  await j.shot("stale-2-after-entry");
  a.write({ id: "probe", name: "entry after the sort", A3: await j.shown("Orders", "A3"), notices: (await a.notices()).slice(-3) });
  await j.undo();
  await page.waitForTimeout(4_000);
  a.write({ id: "probe", name: "undo after the entry", A3: await j.shown("Orders", "A3"), notices: (await a.notices()).slice(-2) });
  a.saved.push({ id: "A3 holds the typed text", expression: "any(c.value=='typed' for c in o['A'])" });
  await a.save("stale-save-1.xlsx");
  await a.save("stale-save-2.xlsx");
  await j.shot("stale-3-after-save");
});

export const probes = { stale, saving, repaint, probeSortDesc: probe("sort-descending", "B2"), probeSortAsc: probe("sort-ascending", "B2"), probeBold: probe("toggle-bold", "A2"), probeInsert: probe("insert-rows", "A3") };
