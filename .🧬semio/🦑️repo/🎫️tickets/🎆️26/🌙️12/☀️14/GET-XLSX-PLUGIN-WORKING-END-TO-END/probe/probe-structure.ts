/** 🔬️ Is a row inserted in the document or only not drawn? Shortcut first, then the command; after each the formula bar and the saved file are read. Usage: `bun probe-structure.ts` */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

await inBrowser(async (j) => {
  const read = async (label: string) => {
    const cells: Record<string, string> = {};
    for (const ref of ["A2", "A3", "C1", "D1"]) {
      await j.select("Lines", ref);
      await j.page.waitForTimeout(300);
      cells[ref] = `${await j.shown("Lines", ref)} / bar ${await j.formulaBar("Lines").inputValue().catch(() => "?")}`;
    }
    console.log("[probe]", label, JSON.stringify(cells));
    const file = join(j.out, `${label}.xlsx`);
    const saved = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, file, 90_000);
    const python = "/Users/ueli/Documents/semio/.venv/bin/python";
    const run = saved.ok ? spawnSync(python, ["-I", "-W", "ignore", "-c", "import openpyxl,sys; ws=openpyxl.load_workbook(sys.argv[1]).active; print({c.coordinate: c.value for r in ws.iter_rows() for c in r if c.value is not None})", file], { encoding: "utf8" }) : null;
    console.log("[probe]", label, "file", run ? run.stdout.trim() || run.stderr.slice(-300) : JSON.stringify(saved.notes));
  };
  j.page.on("console", (message) => { if (/refus|error|fault/iu.test(message.text()) && !message.text().includes("stallprobe")) console.log("[probe] console", message.type(), message.text().slice(0, 500)); });
  await j.open(workbook([{ name: "Lines", cells: [...rowCells([[1], [2], [3]]), { ref: "C1", formula: "SUM(A1:A3)", value: 6 }, { ref: "D1", formula: "A3", value: 3 }] }]), "Lines.xlsx", "Lines", { A2: "2" });
  await j.select("Lines", "A2");
  await j.press("insertRows");
  await j.page.waitForTimeout(8_000);
  await read("after-shortcut");
  await j.select("Lines", "A2");
  await j.command("insert-rows");
  await j.page.waitForTimeout(8_000);
  await read("after-command");
})("en", "probe-structure", join(import.meta.dir, "../🗑️generated/pane/probe-structure"));
