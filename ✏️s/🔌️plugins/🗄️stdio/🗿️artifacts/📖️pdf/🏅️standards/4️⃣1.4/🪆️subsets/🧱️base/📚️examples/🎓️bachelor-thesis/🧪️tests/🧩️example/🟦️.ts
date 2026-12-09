/** 🔬️ Example `bachelor-thesis`: the leaf names its slug and every asset ships real content. */
import { expect, test } from "bun:test";
import { readdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ID } from "../../🟦️.ts";

const assets = join(dirname(fileURLToPath(import.meta.url)), "../../🖼️assets");
const files = (dir: string): string[] => readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? files(join(dir, entry.name)) : [join(dir, entry.name)]));

test("the leaf id is the slug", () => expect(ID).toBe("bachelor-thesis"));

test("every asset ships real content", () => {
  const found = files(assets);
  expect(found.length).toBeGreaterThan(0);
  for (const file of found) expect(statSync(file).size, file).toBeGreaterThan(0);
});
