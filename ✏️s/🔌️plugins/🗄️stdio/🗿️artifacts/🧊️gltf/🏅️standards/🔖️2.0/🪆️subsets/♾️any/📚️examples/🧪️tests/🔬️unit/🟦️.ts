/** 🧳️ Every bundled `stdio.gltf` example ships all it references, as judged by the Khronos glTF validator. */
import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import * as validator from "gltf-validator";

const examples = join(dirname(fileURLToPath(import.meta.url)), "../..");
const models = (dir: string): string[] => readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? models(join(dir, entry.name)) : /\.(glb|gltf)$/u.test(entry.name) ? [join(dir, entry.name)] : []));
const leaves = readdirSync(examples, { withFileTypes: true }).filter((entry) => entry.isDirectory() && existsSync(join(examples, entry.name, "🖼️assets"))).map((entry) => entry.name);

test.each(leaves.filter((leaf) => leaf !== "🌱️metabolism"))("%s ships a model", (leaf) => {
  expect(models(join(examples, leaf, "🖼️assets")).length).toBeGreaterThan(0);
});

test.each(leaves.flatMap((leaf) => models(join(examples, leaf, "🖼️assets"))))("%s is self-contained and valid", async (model) => {
  const report = await validator.validateBytes(new Uint8Array(readFileSync(model)), { externalResourceFunction: (uri: string) => Promise.reject(new Error(`external resource ${uri}`)) });
  expect((report.info.resources ?? []).filter((resource: { storage: string }) => resource.storage === "external")).toEqual([]);
  expect(report.issues.numErrors).toBe(0);
});
