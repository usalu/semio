import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { checkoutSnapshotBaseV1, withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readServingPublication, resolveServingRegistryRoot } from "./serving-publication.mjs";

test("the serving catalog is read from the proved checkout after a live edit", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const workspace = await mkdtemp(join(generated, "serving-catalog-"));
  const path = "publisher/catalog", file = "registry.json", catalog = join(workspace, path);
  const base = checkoutSnapshotBaseV1(workspace);
  try {
    await mkdir(catalog, { recursive: true });
    const text = JSON.stringify({ catalog: "retained" });
    await writeFile(join(catalog, file), text);
    await withCheckoutSnapshotV1({ workspace, entries: ["publisher"], settle: false, fresh: true, observation: { settleMilliseconds: 0 } }, async cut => {
      await writeFile(join(catalog, file), JSON.stringify({ catalog: "live" }));
      const receipt = { version: 1, digest: "a".repeat(64), bytes: 42, catalog: { sourceDigest: cut.digest, catalogRoot: join(cut.root, path) } };
      expect(readServingPublication("[semio-os-mcp] serving-publication " + JSON.stringify(receipt))).toEqual(receipt);
      const root = await resolveServingRegistryRoot(path, workspace, receipt, true);
      using db = new Database(":memory:");
      expect(JSON.parse(await readFile(join(root, file), "utf8"))).toEqual(db.query("select json_extract(?1, '$.catalog') as catalog").get(text));
      await expect(resolveServingRegistryRoot(path, workspace, { ...receipt, catalog: { ...receipt.catalog, sourceDigest: receipt.digest } }, true)).rejects.toThrow("checkout digest");
      await expect(resolveServingRegistryRoot(path, workspace, { ...receipt, catalog: { ...receipt.catalog, catalogRoot: catalog } }, true)).rejects.toThrow("preserve the configured checkout path");
      await expect(resolveServingRegistryRoot(path, workspace, undefined, true)).rejects.toThrow("did not prove a held catalog");
    });
  } finally {
    await rm(base, { recursive: true, force: true });
    await rm(workspace, { recursive: true, force: true });
  }
});
