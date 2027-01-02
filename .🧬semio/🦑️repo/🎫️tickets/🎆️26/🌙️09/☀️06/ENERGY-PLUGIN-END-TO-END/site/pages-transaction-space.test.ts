import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { withPagesTransaction } from "./pages-transaction.ts";
import fixture from "./pages-transaction-space.fixture.json" with { type: "json" };

const generated = resolve(import.meta.dir, "../🗑️generated");
mkdirSync(generated, { recursive: true });

for (const row of fixture.cases) test(row.name, async () => {
  const root = mkdtempSync(join(generated, "pages-size-"));
  const site = join(root, "s");
  const candidate = join(root, "c");
  mkdirSync(site);
  mkdirSync(join(candidate, fixture.tree), { recursive: true });
  writeFileSync(join(site, fixture.file), fixture.old);
  writeFileSync(join(candidate, fixture.file), fixture.next);
  writeFileSync(join(candidate, fixture.tree, fixture.treeFile), fixture.asset);
  try {
    await withPagesTransaction(site, async transaction => {
      let prepared = false;
      const install = transaction.install(candidate, [fixture.tree], [fixture.file], () => {}, () => {
        prepared = true;
      });
      if (row.accepted) {
        await install;
        expect(prepared).toBe(true);
        expect(readFileSync(join(site, fixture.file), "utf8")).toBe(fixture.next);
        expect(readFileSync(join(site, fixture.tree, fixture.treeFile), "utf8")).toBe(fixture.asset);
      } else {
        const required = fixture.requiredBlocks * fixture.blockBytes;
        const available = row.availableBlocks * fixture.blockBytes;
        await expect(install).rejects.toThrow(`Pages staging needs ${required} bytes with ${available} bytes available`);
        expect(prepared).toBe(false);
        expect(readdirSync(site)).toEqual([fixture.file]);
        expect(readFileSync(join(site, fixture.file), "utf8")).toBe(fixture.old);
      }
      expect(transaction.recover()).toBeNull();
      expect(readFileSync(join(candidate, fixture.file), "utf8")).toBe(fixture.next);
    }, {
      volumeSpace: () => ({ bsize: BigInt(fixture.blockBytes), bavail: BigInt(row.availableBlocks) }),
    });
  } finally {
    rmSync(root, { force: true, recursive: true });
  }
});
