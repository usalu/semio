import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { publishedModules } from "./guarded-play.ts";
import fixture from "./publication-readiness-fixture.json";

test("only active paired receipts with browser wrappers and core are ready", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "publication-readiness-"));
  try {
    for (const row of fixture.cases) {
      const staged = join(root, "modules", row.id);
      const model = join(root, "component-models", row.id);
      const generation = "a".repeat(24);
      const receipt = JSON.stringify({ pluginId: row.id, wasmSha256: "b".repeat(64) });
      await mkdir(staged, { recursive: true });
      await mkdir(join(model, generation), { recursive: true });
      await writeFile(join(staged, "🧾️receipt.json"), receipt);
      await writeFile(join(model, "head.json"), JSON.stringify({ version: 1, generation: row.active ? generation : "c".repeat(24) }));
      await writeFile(join(model, generation, "🧾️receipt.json"), row.match ? receipt : receipt + " ");
      if (row.model !== false) await writeFile(join(model, generation, "📦️component.wasm"), "fixture");
      for (const file of row.files) await writeFile(join(staged, file), "fixture");
    }
    const receipts = await publishedModules(root);
    expect(receipts.map(row => row.pluginId).sort()).toEqual(fixture.expected);
    expect(receipts.map(row => row.directory).sort()).toEqual(fixture.expected.map(id => join(root, "modules", id)));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
