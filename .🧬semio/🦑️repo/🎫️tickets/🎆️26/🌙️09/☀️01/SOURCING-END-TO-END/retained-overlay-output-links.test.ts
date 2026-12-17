import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { lstatSync, mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { settlePlaygroundOverlayLinkV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🟦️.ts";
import cases from "./retained-overlay-output-link-vectors.json" with { type: "json" };

test("only verified generated Products links are removed from the writable copy", async () => {
  using db = new Database(":memory:");
  const decide = db.query("select case when ?1 and ?2 in ('overlay-products','original-products') then 'removed' when ?2='internal' and ?3 then 'kept' else 'refused' end as outcome");
  for (const row of cases) {
    const area = mkdtempSync(join(import.meta.dir, "🗑️generated/overlay-link-"));
    try {
      const root = join(area, "overlay"), products = join(root, "store"), original = join(area, "original-products");
      const targets: Record<string, string> = {
        "overlay-products": join(products, "publication"),
        "original-products": join(original, "publication"),
        internal: join(root, "actual"),
        outside: join(area, "external"),
        "similar-name": join(area, "original-products-extra", "publication"),
      };
      const path = join(root, row.entry), target = targets[row.zone]!;
      mkdirSync(dirname(path), { recursive: true });
      if (row.exists) mkdirSync(target, { recursive: true });
      symlinkSync(process.platform === "win32" ? target : relative(dirname(path), target), path, process.platform === "win32" ? "junction" : "dir");
      const generated = row.entry.split(sep).join("/").split("/").some(part => part === "dist" || part === "📤️dist");
      expect((decide.get(Number(generated), row.zone, Number(row.exists)) as { outcome: string }).outcome, row.name).toBe(row.outcome);
      const settle = settlePlaygroundOverlayLinkV1(path, root, [products, original]);
      if (row.outcome === "refused") await expect(settle).rejects.toThrow();
      else await settle;
      expect(lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink() ?? false, row.name).toBe(row.outcome !== "removed");
      if (row.exists) expect(lstatSync(target).isDirectory(), row.name).toBe(true);
    } finally { rmSync(area, { recursive: true, force: true }); }
  }
});
