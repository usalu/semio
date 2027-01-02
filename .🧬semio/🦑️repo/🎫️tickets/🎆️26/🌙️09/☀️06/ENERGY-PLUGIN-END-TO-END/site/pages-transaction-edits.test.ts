import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { withPagesTransaction } from "./pages-transaction";
import fixture from "./pages-transaction-edits.fixture.json" with { type: "json" };

const generated = resolve(import.meta.dir, "../🗑️generated");
const journals = resolve(import.meta.dir, "../../../../🌙️12/☀️29/BEM/🗑️generated/p");
mkdirSync(generated, { recursive: true });

for (const row of fixture.cases) test(`keeps an edit to ${row.changed} at ${row.checkpoint}`, async () => {
  const root = mkdtempSync(join(generated, "pg-edit-"));
  const site = join(realpathSync(root), "s");
  const candidate = join(root, "c");
  mkdirSync(site);
  mkdirSync(join(candidate, fixture.tree), { recursive: true });
  writeFileSync(join(site, fixture.file), fixture.old);
  writeFileSync(join(candidate, fixture.file), fixture.next);
  writeFileSync(join(candidate, fixture.tree, fixture.asset), fixture.assetText);
  const target = join(site, row.changed);
  const journal = join(journals, "t-" + createHash("sha256").update(site).digest("base64url").slice(0, 16));
  try {
    await expect(withPagesTransaction(site, async transaction => {
      await transaction.install(candidate, [fixture.tree], [fixture.file], () => {}, async phase => {
        if (phase === row.checkpoint) {
          await Promise.resolve();
          writeFileSync(target, fixture.edit);
        }
      });
    }, { volumeSpace: () => ({ bsize: 1024n, bavail: 100n }) })).rejects.toThrow("Pages recovery refused");
    expect(readFileSync(target, "utf8")).toBe(fixture.edit);
    const retained = JSON.parse(readFileSync(join(journal, "journal.json"), "utf8"));
    expect(retained.state).toBe("prepared");
    expect(retained.files[0].name).toBe(fixture.file);
    if (row.checkpoint === "before:commit") {
      const fileEdit = row.changed === fixture.file;
      writeFileSync(target, fileEdit ? fixture.next : fixture.assetText);
      const point = fileEdit ? "after:prepare-restore:" + fixture.file : "before:restore:" + fixture.tree;
      await expect(withPagesTransaction(site, async transaction => {
        transaction.recover(phase => {
          if (phase === point) writeFileSync(target, fixture.edit);
        });
      })).rejects.toThrow("Pages transaction image changed");
      expect(readFileSync(target, "utf8")).toBe(fixture.edit);
      expect(JSON.parse(readFileSync(join(journal, "journal.json"), "utf8")).state).toBe("prepared");
    }
  } finally {
    if (existsSync(journal) && readFileSync(join(journal, ".owner"), "utf8") === site) rmSync(journal, { recursive: true, force: true });
    rmSync(root, { recursive: true, force: true });
  }
});
