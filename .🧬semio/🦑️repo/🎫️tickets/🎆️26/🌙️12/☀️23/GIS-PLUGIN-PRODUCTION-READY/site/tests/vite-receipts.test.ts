/** 🧪️ Rejects missing or falsely owned managed GIS inventories. */
import { test, expect } from "bun:test";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { inspect } from "../verify-vite-receipts.ts";

test("owner and complete route inventory are required", async () => {
  const parent = resolve(import.meta.dir, "../../🗑️generated/site");
  await mkdir(parent, { recursive: true });
  const root = await mkdtemp(join(parent, "v-"));
  const owner = "os-dev:gis2d:react";
  const entry = join(root, "index.html");
  const manifest = join(root, ".semio-artifact.json");

  try {
    await writeFile(entry, "ok");
    await writeFile(manifest, JSON.stringify({ version: 1, owner, files: ["index.html"] }));
    expect((await inspect(root, owner)).files).toBe(1);
    await expect(inspect(root, "os-dev:gis3d:react")).rejects.toThrow();
    await rm(entry);
    await expect(inspect(root, owner)).rejects.toThrow();
    await rm(manifest);
    await expect(inspect(root, owner)).rejects.toThrow();
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
