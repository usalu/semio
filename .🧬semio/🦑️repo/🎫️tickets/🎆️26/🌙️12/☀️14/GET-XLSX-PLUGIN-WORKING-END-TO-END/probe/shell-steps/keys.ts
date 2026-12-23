/** ⌨️ Every new shortcut with the event log: what the page did with the key (prevented or not), what opened, where the focus went and where Escape brings it back. */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { log } from "./log.ts";
export default async (j: any, { out }: any) => {
  const parts: string[] = [];
  const read = await log(j);
  const focus = () => j.page.evaluate(() => { const e = document.activeElement as HTMLElement | null; return `${e?.tagName.toLowerCase()} "${(e?.getAttribute("aria-label") ?? e?.closest("label")?.textContent ?? e?.id ?? "").trim().slice(0, 50)}"`; });
  const dialogs = () => j.page.getByRole("dialog").evaluateAll((all: Element[]) => all.map((e) => `${e.getAttribute("aria-label") ?? document.getElementById(e.getAttribute("aria-labelledby") ?? "")?.textContent ?? "NO NAME"}`));
  const chooser: string[] = [];
  const seen = () => void chooser.push("chooser");
  j.page.on("filechooser", seen);
  const go = async (cell: string) => { await j.select("Data", cell); await j.page.waitForTimeout(700); };
  const step = async (name: string, cell: string, chord: string, before = "") => {
    try {
      await go(cell); if (before) await j.page.keyboard.type(before);
      await read(); chooser.length = 0;
      const notices = (await j.s.notices()).length;
      const downloads = j.s.downloads.length;
      await j.page.keyboard.press(chord); await j.page.waitForTimeout(name === "save" ? 6_000 : 1_500);
      const events = (await read()).split("\n").filter((line: string) => /keydown/u.test(line)).join(" | ");
      parts.push(`${name} ${chord}: focus ${await focus()}; dialogs ${JSON.stringify(await dialogs())}; chooser ${chooser.length}; downloads ${j.s.downloads.length - downloads}; notices ${JSON.stringify((await j.s.notices()).slice(notices))}; ${cell}=${await j.shown("Data", cell)}\n   ${events}`);
      await j.shot(`key-${name}`);
      if (name === "save" && j.s.downloads.length > downloads) { const file = join(out, "saved.xlsx"); await j.s.downloads.at(-1).saveAs(file); parts.push(`   file ${cell}: ${spawnSync("/Users/ueli/Documents/semio/.venv/bin/python", ["-I", "-c", `import openpyxl,sys;print(openpyxl.load_workbook(sys.argv[1])['Data']['${cell}'].value)`, file], { encoding: "utf8" }).stdout.trim()}`); }
      await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(500);
      parts.push(`   after Escape: focus ${await focus()}; dialogs ${(await dialogs()).length}`);
      if ((await dialogs()).length) { await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(300); }
    } catch (error) { parts.push(`${name}: FAILED ${String(error).slice(0, 200)}`); }
  };
  await step("save", "N2", "ControlOrMeta+s", "77");
  await step("open", "B4", "ControlOrMeta+o");
  await step("search", "B4", "Alt+q");
  await step("print", "B4", "ControlOrMeta+p");
  await step("format", "B4", "ControlOrMeta+1");
  await step("date", "N3", "Control+;");
  await step("sum", "N4", "Alt+=");
  await step("absolute", "N5", "F4", "=A1");
  j.page.off("filechooser", seen);
  return parts.join("\n");
};
