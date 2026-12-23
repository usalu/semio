/** 🔬️ Every paste route, once with the command bar as staged and once with its yield taken out: which element gets keydown, paste and beforeinput, whether the
 * default was prevented, which shell action is dispatched with which arguments, and what the cells show. Needs a served pane on the frozen copy.
 * Usage: `bun probe-paste-routes.ts [--variant=staged|no-yield]` (both by default). */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { apple, inBrowser, type Seat } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const chord = "/Users/ueli/.l/3f08/xlsx-run/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🎯️chord/🟦️.ts";
const out = join(import.meta.dir, "../🗑️generated/pane/probe-paste");
const data = [["name", "qty", "price"], ["apple", 3, 1.5], ["pear", 5, 2], ["plum", 7, 2.5]] as const;
const mod = apple ? "Meta" : "Control";

/** 👂️ Logs the three events with their target, and after they bubbled whether something prevented them. */
function listen(): void {
  const describe = (element: Element | null) => {
    const cell = element?.closest('[role="gridcell"]');
    const row = element?.closest("[data-table-row-index]")?.getAttribute("data-table-row-index");
    return `${element?.tagName}${cell ? ` cell ${row}/${cell.getAttribute("data-table-column-index")} mode=${cell.getAttribute("data-cell-mode")}` : ""}${element?.hasAttribute("data-table-pending-editor") ? " pending-editor" : ""}`;
  };
  for (const type of ["keydown", "paste", "beforeinput", "copy", "cut"]) {
    window.addEventListener(type, (event) => {
      const key = (event as KeyboardEvent).key;
      if (type === "keydown" && !(event as KeyboardEvent).metaKey && !(event as KeyboardEvent).ctrlKey) return;
      const target = describe(event.target as Element);
      setTimeout(() => console.log(`[probe] ${type} ${key ?? (event as InputEvent).inputType ?? ""} on ${target} prevented=${event.defaultPrevented}`), 0);
    }, true);
  }
}

const routes: readonly (readonly [string, (j: Seat) => Promise<void>, readonly string[]])[] = [
  ["own copy", async (j) => { await j.select("Data", "A1:B2"); await j.chord("c"); await j.page.waitForTimeout(2_000); await j.select("Data", "E1"); await j.chord("v"); }, ["E1", "F1", "E2", "F2"]],
  ["tab text", async (j) => { await j.setClipboard("1.5\t2\n3\t4"); await j.select("Data", "E5"); await j.chord("v"); }, ["E5", "F5", "E6", "F6"]],
  ["html table", async (j) => { await j.page.evaluate(() => navigator.clipboard.write([new ClipboardItem({ "text/html": new Blob(["<table><tr><td><b>bold</b></td><td>12</td></tr></table>"], { type: "text/html" }), "text/plain": new Blob(["bold\t12"], { type: "text/plain" }) })])); await j.select("Data", "E8"); await j.chord("v"); }, ["E8", "F8"]],
  ["64 x 8", async (j) => { await j.setClipboard(Array.from({ length: 64 }, (_, row) => Array.from({ length: 8 }, (_, column) => row * 8 + column).join("\t")).join("\n")); await j.select("Data", "H10"); await j.chord("v"); }, ["H10", "O10", "H73"]],
  ["cut and paste", async (j) => { await j.select("Data", "A3:B3"); await j.chord("x"); await j.page.waitForTimeout(2_000); console.log("[probe] clipboard after cut", JSON.stringify(await j.page.evaluate(() => navigator.clipboard.readText()))); await j.select("Data", "E12"); await j.chord("v"); }, ["A3", "E12", "F12"]],
  ["ctrl+d over two areas", async (j) => {
    await j.select("Data", "B2:B3");
    await j.cell("Data", "C3").click({ modifiers: [mod] });
    await j.cell("Data", "C4").click({ modifiers: ["Shift", mod] });
    console.log("[probe] selection reads", await j.selection("Data"));
    await j.chord("d");
  }, ["B3", "C4"]],
];

const run = (variant: string) =>
  inBrowser(async (j) => {
    j.page.on("console", (message) => { const text = message.text(); if (text.startsWith("[probe]") || (/refus|fault/iu.test(text) && !text.includes("stallprobe"))) console.log(`${variant} ${text.slice(0, 500)}`); });
    await j.page.addInitScript(listen);
    await j.page.route((url) => /shell-actions\/(%F0%9F%9F%A6%EF%B8%8F|🟦️)\.ts$/u.test(url.pathname) || /shell-actions\/🟦️\.ts$/u.test(decodeURIComponent(url.pathname)), async (route) => {
      const response = await route.fetch();
      const body = await response.text();
      const hook = "const requestedWindowId = inputActionWindowV1(";
      if (!body.includes(hook)) console.log("[probe] the dispatch hook was not found");
      await route.fulfill({ response, body: body.replace(hook, `console.log("[probe] action", requested.action, JSON.stringify(requested.args ?? null, (key, value) => typeof value === "string" && value.length > 80 ? value.slice(0, 80) : value)?.slice(0, 300)); ${hook}`) });
    });
    await j.open(workbook([{ name: "Data", cells: rowCells(data) }]), "Feature.xlsx", "Data", { A2: "apple" });
    for (const [name, act, cells] of routes.filter(([name]) => !process.env.ROUTES || process.env.ROUTES.split(",").includes(name))) {
      console.log(`${variant} === ${name}`);
      try {
        await act(j);
        await j.page.waitForTimeout(8_000);
        const read: Record<string, string> = {};
        for (const reference of cells) { await j.reveal("Data", reference).catch(() => undefined); read[reference] = (await j.shown("Data", reference)) ?? "not drawn"; }
        console.log(`${variant} cells ${JSON.stringify(read)} notices ${JSON.stringify((await j.s.notices()).slice(-2))}`);
      } catch (error) {
        console.log(`${variant} ${name} stopped: ${String(error).slice(0, 300)}`);
      }
      await j.page.keyboard.press("Escape");
    }
  })("en", `probe-paste-${variant}`, join(out, variant));

const wanted = process.argv.find((argument) => argument.startsWith("--variant="))?.slice(10);
const staged = readFileSync(chord, "utf8");
const without = staged.replace(/^ *if \(deferPasteShortcutToApp\(command\.definition\.id.*\n/mu, "");
if (without === staged) throw new Error("the command bar's yield is not where the variant takes it out");
try {
  if (wanted !== "no-yield") await run("staged");
  if (wanted !== "staged") {
    writeFileSync(chord, without);
    await run("no-yield");
  }
} finally {
  writeFileSync(chord, staged);
}
