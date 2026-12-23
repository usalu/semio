/** 🔬️ Workbook shortcuts: Cmd/Ctrl+S while a cell is being edited commits and writes the file (and the browser's own dialog is prevented), what Ctrl+O, Alt+Q (shell
 * search), Ctrl+P (page preview) and Ctrl+1 (format pane, "Number format" focused, no browser tab switch) open, and Ctrl+; , Alt+= and F4. Usage: `bun probe-keys.ts` */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";
import { root } from "../xlsx-window-model-harness.ts";

const out = join(import.meta.dir, "../🗑️generated/pane/keys");
await inBrowser(async (j) => {
  await j.open(workbook([{ name: "Data", cells: rowCells([[1, 2], [3, 4]]) }]), "Keys.xlsx", "Data", { A1: "1" });
  await j.page.evaluate(() => window.addEventListener("keydown", (event) => { if (event.ctrlKey || event.metaKey) setTimeout(() => console.log(`[probe] key ${event.key} prevented=${event.defaultPrevented}`), 0); }, { capture: true }));
  j.page.on("console", (message) => { if (message.text().startsWith("[probe]")) console.log(message.text()); });
  const step = async (name: string, run: () => Promise<string>) => {
    try {
      console.log(`[probe] ${name}: ${await run()}`);
    } catch (error) {
      console.log(`[probe] ${name}: FAILED ${String(error).slice(0, 200)}`);
    }
    await j.shot(name.replaceAll(" ", "-"));
    await j.page.keyboard.press("Escape");
  };
  await step("save while editing", async () => {
    await j.select("Data", "C1");
    await j.editor("Data", "C1");
    await j.page.keyboard.type("77");
    const file = join(out, "saved.xlsx");
    const result = await j.s.download(async () => { await j.page.keyboard.press("ControlOrMeta+s"); }, file, 20_000);
    if (!result.ok) return `no download: ${JSON.stringify(result.notes)}`;
    const read = spawnSync(join(root, ".venv/bin/python"), ["-I", "-c", "import openpyxl,sys;print(openpyxl.load_workbook(sys.argv[1])['Data']['C1'].value)", file], { encoding: "utf8" });
    return `downloaded ${result.name}; C1 in the file: ${read.stdout.trim()}`;
  });
  for (const [name, chord] of [["open", "ControlOrMeta+o"], ["search", "Alt+q"], ["print", "ControlOrMeta+p"], ["format", "ControlOrMeta+1"]] as const)
    await step(`${name} shortcut`, async () => {
      let chooser = false;
      j.page.once("filechooser", () => (chooser = true));
      await j.select("Data", "A1");
      await j.page.keyboard.press(chord);
      await j.page.waitForTimeout(2_000);
      console.log(`[probe] ${name}: focus on ${await j.page.evaluate(() => { const held = document.activeElement; return `${held?.tagName} ${held?.getAttribute("aria-label") ?? held?.closest("label")?.textContent?.trim() ?? held?.id ?? ""}`; })}; tab visible ${await j.page.evaluate(() => document.visibilityState)}`);
      return `file chooser ${chooser}; dialogs ${JSON.stringify(await j.page.getByRole("dialog").evaluateAll((elements) => elements.map((element) => (element.getAttribute("aria-label") || element.textContent || "").slice(0, 80))))}`;
    });
  for (const [name, reference, chord, before] of [["date", "D1", "Control+;", ""], ["autosum", "A3", "Alt+=", ""], ["absolute", "D2", "F4", "=A1"]] as const)
    await step(`${name} shortcut`, async () => {
      await j.select("Data", reference);
      if (before) {
        await j.editor("Data", reference);
        await j.page.keyboard.type(before);
      }
      await j.page.keyboard.press(chord);
      await j.page.waitForTimeout(2_000);
      return `cell reads ${await j.cell("Data", reference).evaluate((element) => element.querySelector("input")?.value ?? element.textContent)}`;
    });
})("en", "keys", out).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
