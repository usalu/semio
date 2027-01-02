import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { activeImportWorkbenchV1 } from "./bim-import-active-workbench.ts";
import vectors from "./bim-import-active-workbench.vectors.json";

test("exact active task brackets real tab selection", async () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT (?1 AND ?2 AND ?3 AND ?4 AND ?5) AS ok");
  for (const row of vectors) {
    let a = 0, s = 0; const clicks: string[] = [];
    const page = { locator(selector: string) { return { first() { return {
      async click() { clicks.push(selector); },
      async waitFor() {
        const good = selector.includes("progressbar") ? row.active[a++] : row.selected[s++];
        if (!good) throw Error("not visible");
      },
    }; } }; } };
    let accepted = true;
    try { await activeImportWorkbenchV1(page, "documentTransfer:one", 10_000); } catch { accepted = false; }
    expect(Number(accepted), row.name).toBe(row.expected);
    expect((oracle.get(...row.active, ...row.selected) as {ok:number}).ok, row.name).toBe(row.expected);
    if (accepted) { expect(clicks[0]).toContain("bim-edit-world"); expect(clicks[1]).toContain("bim-edit-plan"); }
  }
  await expect(activeImportWorkbenchV1({ locator() { throw Error("should not read"); } }, "other", 10_000)).rejects.toThrow("exact document transfer");
});
