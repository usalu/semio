/** 🧰️ One audited command: how it is run through the command palette, what changed on screen, how long it took, and whether undo and redo restore it.
 * @see ./command-audit.ts */
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { mod, until, type Seat } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-grid.ts";

export type Case = {
  id: string;
  name?: string;
  sheet?: string;
  select?: string;
  before?: (a: Audit) => Promise<unknown>;
  args?: readonly (readonly [label: string, value: string])[];
  run?: (a: Audit) => Promise<unknown>;
  after?: (a: Audit) => Promise<unknown>;
  want?: Record<string, string>;
  check?: (a: Audit) => Promise<string | void>;
  undo?: boolean;
  saved?: readonly string[];
  wait?: number;
  category?: string;
  title?: string;
};
type Picture = { cells: string; heads: string; objects: string; panels: string; status: string; tabs: string };
export type Audit = Awaited<ReturnType<typeof audit>>;

const picture = (): Picture => {
  const shown = (e: Element) => e.getClientRects().length > 0;
  const grids = [...document.querySelectorAll('[role="grid"]')].filter(shown);
  const cells = grids.flatMap((grid) => [...grid.querySelectorAll('[role="gridcell"]')].map((cell) => {
    const input = cell.querySelector("input");
    const inner = input ?? [...cell.querySelectorAll("*")].find((e) => e.children.length === 0 && e.textContent?.trim()) ?? cell;
    const s = getComputedStyle(inner), o = getComputedStyle(cell);
    const text = input ? input.value : (cell.textContent ?? "").trim().replace(/^#{3,}(?=.)/u, "");
    const style = cell.hasAttribute("data-active-cell") ? "active" : [s.fontWeight, s.fontStyle, s.textDecorationLine, s.color, o.backgroundColor, o.borderTopStyle].join(",");
    const marks = [cell.getAttribute("aria-colspan") ?? "", cell.hasAttribute("data-annotated") ? "A" : "", cell.querySelectorAll("[data-table-filter], [data-table-choices], svg, img").length || ""].join("");
    return `${grid.getAttribute("aria-label")}!${cell.closest("[data-table-row-index]")?.getAttribute("data-table-row-index")}:${cell.getAttribute("data-table-column-index")}=${text}\u0001${style}${marks}`;
  }));
  const heads = grids.flatMap((grid) => [...grid.querySelectorAll('[role="columnheader"], [role="rowheader"]')].map((h) => (h.textContent ?? "").trim() + h.querySelectorAll("button").length));
  const windows = [...document.querySelectorAll('[data-slot="window"]')].filter(shown);
  const objects = windows.map((w) => [...w.querySelectorAll('img, canvas, [role="img"], [data-slot*="drawing"], [data-slot*="chart"], [data-slot*="object"]')].filter(shown).map((e) => `${e.tagName}${e.getAttribute("aria-label") ?? ""}${(e.textContent ?? "").slice(0, 80)}`).join(";")).join("|");
  const panels = [...document.querySelectorAll('[role="dialog"], [role="alertdialog"], [data-ui-node-key^="xlsx-"], [data-slot="popover-content"], [data-slot="table-print"], [data-slot*="preview"]')].filter(shown)
    .filter((e) => !e.closest('[role="grid"]') && !e.querySelector('[data-slot="command-input"]')).map((e) => `${e.getAttribute("data-ui-node-key") ?? e.getAttribute("role") ?? ""}:${((e as HTMLElement).innerText ?? "").replace(/\s+/g, " ").trim().slice(0, 300)}${(e as HTMLInputElement).value ?? ""}`).join("\n");
  const status = [...document.querySelectorAll('[data-slot="table-selection"], [data-slot="table-summary"]')].filter(shown).map((e) => (e.textContent ?? "").trim()).join("|");
  const tabs = [...document.querySelectorAll('[role="tab"]')].filter(shown).filter((e) => !e.id.startsWith("command") && !e.closest('[id^="command"]')).map((e) => `${(e.textContent ?? "").trim()}${e.getAttribute("aria-selected") === "true" ? "*" : ""}`).join("|") + "#" + grids.map((g) => g.getAttribute("aria-label")).join(",");
  return { cells: cells.join("\n"), heads: heads.join("|"), objects, panels, status, tabs };
};

/** 🔎️ The first few cells that differ, as `Sheet!row:column old>new`. */
export function differences(a: string, b: string, limit = 4): string {
  const read = (text: string) => new Map(text.split("\n").map((line) => { const at = line.indexOf("="); return [line.slice(0, at), line.slice(at + 1)] as const; }));
  const [x, y] = [read(a), read(b)];
  const out: string[] = [];
  let count = 0;
  for (const key of new Set([...x.keys(), ...y.keys()])) {
    if (x.get(key) === y.get(key)) continue;
    count += 1;
    if (out.length >= limit) continue;
    const [was, style] = (x.get(key) ?? "\u0001").split("\u0001");
    const [now, next] = (y.get(key) ?? "\u0001").split("\u0001");
    out.push(was !== now ? `${key} "${was}">"${now}"` : `${key} style ${style}>${next}`);
  }
  return count ? `${count} cells: ${out.join("; ")}` : "";
}

export function audit(j: Seat, out: string, group: string) {
  const { page } = j;
  const results = join(out, "results-r2.jsonl");
  const saved: { id: string; expression: string }[] = [];
  const look = () => page.evaluate(picture);
  const notices = async () => (await j.s.notices()).map((line) => line.slice(0, 220));
  const memory = async () => {
    const session = await page.context().newCDPSession(page);
    await session.send("Performance.enable");
    const { metrics } = (await session.send("Performance.getMetrics")) as { metrics: { name: string; value: number }[] };
    const wasm = await page.evaluate(async () => (await (performance as unknown as { measureUserAgentSpecificMemory?: () => Promise<{ bytes: number }> }).measureUserAgentSpecificMemory?.().catch(() => null))?.bytes ?? null);
    await session.detach();
    const rss = spawnSync("sh", ["-c", "ps -axo rss=,command= | grep -E '[c]hrome-headless-shell|[h]eadless_shell|[C]hromium' | awk '{s+=$1} END {print s}'"], { encoding: "utf8" }).stdout.trim();
    return { heapMiB: Math.round((metrics.find((m) => m.name === "JSHeapUsedSize")?.value ?? 0) / 1048576), agentMiB: wasm === null ? null : Math.round(wasm / 1048576), rssMiB: Math.round(Number(rss) / 1024) };
  };
  const write = (row: Record<string, unknown>) => {
    appendFileSync(results, `${JSON.stringify({ group, ...row })}\n`);
    console.log(`ROW ${JSON.stringify({ group, ...row })}`);
  };
  const cellText = async (address: string) => {
    const [sheet, ref] = address.split("!") as [string, string];
    await j.reveal(sheet, ref).catch(() => undefined);
    return j.shown(sheet, ref);
  };
  const escape = async () => {
    for (let at = 0; at < 2; at += 1) await page.keyboard.press("Escape").catch(() => undefined);
    await page.waitForTimeout(150);
  };
  /** 🧹️ Closes what a command left open: Escape first, as a person would, then the panel's own close button. */
  const closers = page.locator('[data-ui-node-key$="-close"]:visible, [data-ui-node-key*="preview-close"]:visible, [id$="/xlsx-preview-close"]:visible, [role="dialog"] [id="ui.dialog.cancel"]:visible');
  const tidy = async (): Promise<string> => {
    await escape();
    if ((await closers.count()) === 0) return "";
    const left = (await closers.first().evaluate((e) => e.getAttribute("data-ui-node-key") ?? e.id)) as string;
    for (let at = 0; at < 3 && (await closers.count()) > 0; at += 1) await closers.first().click({ timeout: 3_000 }).catch(() => undefined);
    await page.waitForTimeout(200);
    return left;
  };
  const panelOpen = () => page.locator('[id^="command.category."]').first().isVisible().catch(() => false);
  const closePalette = async () => {
    if (await panelOpen()) await page.locator('[id="framework.category.command"]').click({ timeout: 3_000 }).catch(() => undefined);
  };
  let form = "", route = "";
  /** 🏷️ The command's name as this build's menus show it; until they are listed, as the command panel of the first audit did. */
  const titles = (): Record<string, string> => {
    const clean = (text: string) => text.replace(/^\d+ /u, "").replace(/\s+(?:[⌘⌥⇧⌃]|Control|F\d)[^ ]*$/u, "").replace(/\s*[…]+$/u, "");
    const read = (file: string) => (existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as { menus: Record<string, [string, string][]>; panel?: Record<string, [string, string][]> }) : undefined);
    const old = Object.values(read(join(out, `discover-${j.locale}`, `discover-${j.locale}.json`))?.panel ?? {}).flat();
    const now = Object.values(read(join(out, `r2-discover-${j.locale}`, `discover-${j.locale}.json`))?.menus ?? {}).flat();
    return Object.fromEntries([...old, ...now].filter(([id]) => id.includes("editor.")).map(([id, text]) => [id.split("editor.").at(-1)!, clean(text)]));
  };
  /** 🔎️ Runs a command as a person does: Alt+Q, its title, Enter; a command that needs an answer then shows its form, which is filled and executed. */
  const invoke = async (test: Case, before?: Picture): Promise<number> => {
    form = "";
    route = "search";
    const title = titles()[test.id] ?? test.title ?? test.id.replaceAll("-", " ");
    const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
    await page.keyboard.press("Alt+q");
    if (!(await input.waitFor({ state: "visible", timeout: 4_000 }).then(() => true, () => false))) throw new Error("Alt+Q does not open the search");
    await input.fill(title);
    const items = page.locator('[data-slot="command-item"]');
    const item = page.locator(`[data-slot="command-item"][data-command-item-id$=".${test.id}"], [data-slot="command-item"][data-command-item-id="${test.id}"]`).first();
    if (!(await item.waitFor({ state: "visible", timeout: 4_000 }).then(() => true, () => false))) {
      const listed = (await items.allInnerTexts()).slice(0, 4).join(" / ").replace(/\s+/g, " ");
      await page.keyboard.press("Escape");
      throw new Error(`the search for "${title}" does not list it: ${listed}`);
    }
    const first = (await items.first().getAttribute("data-command-item-id")) ?? "";
    let started = performance.now();
    if (first === test.id || first.endsWith(`.${test.id}`)) await page.keyboard.press("Enter");
    else {
      route = `search, listed below ${first.split(".").at(-1)}`;
      await item.click({ timeout: 4_000 });
    }
    const execute = page.locator(`[id^="command-"][id$=".${test.id}-execute"]`).first();
    let asks = false;
    await input.waitFor({ state: "hidden", timeout: 4_000 }).catch(() => undefined);
    await until(1_200, async () => {
      if (await execute.isVisible()) return (asks = true);
      if (!before) return false;
      const now = await look();
      return now.cells !== before.cells || now.objects !== before.objects || now.panels !== before.panels;
    });
    if (asks) {
      form = await page.evaluate((id) => [...document.querySelectorAll<HTMLElement>(`[id^="command-"][id*=".${id}"]`)].filter((e) => e.matches("label, [id$='.label']") && e.getClientRects().length > 0).map((e) => e.innerText.trim()).filter(Boolean).join(", ") || "command panel", test.id);
      for (const [name, value] of test.args ?? []) await page.getByLabel(name, { exact: true }).last().fill(value, { timeout: 8_000 });
      started = performance.now();
      await execute.click({ timeout: 8_000 });
    } else if (test.args?.length) throw new Error("the command asks for no argument");
    return started;
  };
  const changed = (a: Picture, b: Picture) => (Object.keys(a) as (keyof Picture)[]).filter((key) => a[key] !== b[key]);
  /** 👉️ Moves the selection away and back, as a person who sees nothing happen does; returns what only then appears. */
  const nudge = async (sheet: string, test: Case): Promise<string> => {
    if (!(await j.grid(sheet).isVisible())) return "";
    const was = await look();
    await j.select(sheet, "H30").catch(() => undefined);
    await page.waitForTimeout(700);
    await j.select(sheet, test.select ?? "A1").catch(() => undefined);
    await page.waitForTimeout(700);
    const is = await look();
    const ignore = new Set([...was.cells.split("\n"), ...is.cells.split("\n")].filter((line) => line.includes("\u0001active")).map((line) => line.slice(0, line.indexOf("="))));
    const rest = (cells: string) => cells.split("\n").filter((line) => !ignore.has(line.slice(0, line.indexOf("=")))).join("\n");
    return differences(rest(was.cells), rest(is.cells), 3) || (was.heads !== is.heads ? "headers" : was.objects !== is.objects ? "objects" : "");
  };
  const run = async (test: Case) => {
    const sheet = test.sheet ?? "Orders";
    const row: Record<string, unknown> = { id: test.id, name: test.name ?? test.id, selection: test.select ?? "" };
    const faults = j.s.faults.length;
    try {
      await tidy();
      await closePalette();
      await page.locator('[id^="mode-dock-tab-"][id$="-framework.window.table"]').first().click({ timeout: 4_000 }).catch(() => undefined);
      if (test.select) await j.select(sheet, test.select).catch((error) => { row.selectFailed = String(error).slice(0, 200); });
      await test.before?.(a);
      const before = await look(), seen = (await notices()).length, downloads = j.s.downloads.length;
      let started = performance.now();
      if (test.run) await test.run(a);
      else started = await invoke(test, before);
      if (form) row.form = form;
      if (!test.run && route !== "search") row.route = route;
      let now = before, first = 0;
      await until(test.wait ?? 6_000, async () => {
        now = await look();
        const other = changed(before, now).filter((key) => key !== "status");
        if (other.length || (await notices()).length > seen || j.s.downloads.length > downloads) return (first = performance.now() - started);
        return false;
      });
      if (first) {
        let stable = performance.now(), last = now;
        while (performance.now() - stable < 700 && performance.now() - started < 20_000) {
          await page.waitForTimeout(100);
          const next = await look();
          if (changed(last, next).length) { stable = performance.now(); last = next; row.settledMs = Math.round(stable - started); }
        }
        now = last;
      }
      row.ms = first ? Math.round(first) : null;
      await closePalette();
      await test.after?.(a);
      if (test.after) {
        await page.waitForTimeout(400);
        const follow = performance.now();
        now = await look();
        row.afterMs = Math.round(performance.now() - follow);
      }
      if ((test.undo || test.want) && !test.after) {
        const late = await nudge(sheet, test);
        if (late) { row.drawnOnlyAfterMoving = late; now = await look(); }
      }
      row.changed = changed(before, now);
      row.cells = differences(before.cells, now.cells);
      if (before.panels !== now.panels) row.panel = now.panels.replace(before.panels, "").slice(0, 500);
      if (before.objects !== now.objects) row.objects = `${before.objects.slice(0, 120)} > ${now.objects.slice(0, 200)}`;
      if (before.tabs !== now.tabs) row.tabs = now.tabs.slice(0, 200);
      if (before.heads !== now.heads) row.heads = "headers changed";
      row.notices = (await notices()).slice(seen).slice(-4);
      if (j.s.downloads.length > downloads) row.download = j.s.downloads.at(-1)!.suggestedFilename();
      if (test.want) {
        const wrong: string[] = [];
        for (const [address, wanted] of Object.entries(test.want)) {
          let actual: string | null = null;
          if (!(await until(8_000, async () => (actual = await cellText(address)) === wanted))) wrong.push(`${address} shows ${JSON.stringify(actual)} not ${JSON.stringify(wanted)}`);
        }
        row.wrong = wrong.join("; ");
      }
      if (test.check) row.check = (await test.check(a).then((text) => text ?? "ok", (error) => `FAILED ${String(error).slice(0, 250)}`));
      if (!first && !test.after) await j.shot(`nothing-${row.name}`);
      if (test.undo) {
        const left = await tidy();
        if (left) row.escapeLeaves = left;
        if (test.select && (await j.grid(sheet).isVisible())) await j.select(sheet, test.select).catch(() => undefined);
        const done = await look();
        const same = (p: Picture) => p.cells === before.cells && p.heads === before.heads && p.objects === before.objects;
        const undoStarted = performance.now();
        await j.undo();
        let back = done;
        let restored = await until(5_000, async () => same((back = await look())));
        if (!restored) {
          const late = await nudge(sheet, test);
          if (late) { row.undoDrawnOnlyAfterMoving = late; restored = same((back = await look())); }
        }
        row.undo = restored ? "restores" : `NOT restored (${differences(before.cells, back.cells, 3)}${before.heads !== back.heads ? " headers" : ""}${before.objects !== back.objects ? " objects" : ""})`;
        row.undoMs = Math.round(performance.now() - undoStarted);
        await j.redo();
        const redone = await until(8_000, async () => { const p = await look(); return p.cells === done.cells && p.heads === done.heads && p.objects === done.objects; });
        if (!redone) row.redo = `NOT redone (${differences(done.cells, (await look()).cells, 3)})`;
        row.undoNotices = (await notices()).slice(seen).filter((line) => !(row.notices as string[]).includes(line)).slice(-3);
      }
      for (const expression of test.saved ?? []) saved.push({ id: String(row.name), expression });
    } catch (error) {
      row.error = String(error instanceof Error ? error.message : error).replace(/\u001b\[[0-9;]*m/g, "").slice(0, 500);
      await j.shot(`error-${row.name}`);
    }
    row.escapeLeaves ??= (await tidy().catch(() => "")) || undefined;
    row.faults = j.s.faults.slice(faults).map((line) => line.slice(0, 250)).slice(0, 4);
    write(row);
  };
  /** 💾️ Saves once and asks openpyxl about every expectation of the group. */
  const save = async (file = `${group}.xlsx`) => {
    const row: Record<string, unknown> = { id: "save", name: `save ${group}` };
    const faults = j.s.faults.length, seen = (await notices()).length;
    try {
      await escape();
      const path = join(out, file);
      const started = performance.now();
      let clicked = started;
      const result = await j.s.download(async () => { clicked = await invoke({ id: "saveArtifactFile", category: "transfer" }); await closePalette(); }, path, 60_000);
      row.ms = Math.round(performance.now() - clicked);
      if (!result.ok) row.error = `no file: ${JSON.stringify(result.notes)}`;
      else {
        const check = spawnSync(process.env.XLSX_ORACLE_PYTHON!, ["-I", "-W", "ignore", join(import.meta.dir, "command-audit-check.py"), path, JSON.stringify(saved.map((s) => s.expression))], { encoding: "utf8", timeout: 90_000 });
        row.checks = saved.length;
        row.savedFailed = check.status === 0 ? (JSON.parse(check.stdout) as number[]).map((at) => `${saved[at]!.id}: ${saved[at]!.expression}`) : check.stderr.slice(-400);
        row.savedPassed = check.status === 0 ? saved.filter((_, at) => !(JSON.parse(check.stdout) as number[]).includes(at)).map((s) => s.id) : [];
      }
    } catch (error) {
      row.error = String(error).slice(0, 400);
    }
    row.notices = (await notices()).slice(seen).slice(-3);
    row.escapeLeaves ??= (await tidy().catch(() => "")) || undefined;
    row.faults = j.s.faults.slice(faults).slice(0, 3);
    write(row);
    saved.length = 0;
  };
  const a = { j, page, out, run, save, write, look, invoke, escape, tidy, closePalette, memory, notices, cellText, saved };
  return a;
}
