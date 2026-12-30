import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "./ifc-zip-filename-cases.json";
import schema from "./ifc-zip-filename.schema.json";

const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-zip.ts");
const { openIfcZip } = await import(pathToFileURL(prototype).href);
const directory = resolve(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-zip-filename"));
const source = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"));
const oracle = JSON.parse(await readFile(join(directory, "oracle.json"), "utf8"));

test("neutral filename fixture conforms to schema", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  expect(new Set(fixture.cases.map(vector => vector.id)).size).toBe(fixture.cases.length);
  for (const vector of fixture.cases) {
    if ("localHex" in vector) expect(vector.localHex!.length).toBe(vector.centralHex.length);
  }
});

for (const vector of fixture.cases) {
  test("IFCZIP filename: " + vector.id, async () => {
    const bytes = await readFile(join(directory, vector.id + ".ifczip"));
    const member = openIfcZip(new Blob([bytes]));
    if (!vector.accepted) {
      await expect(member).rejects.toThrow();
      return;
    }
    const observed = await member;
    const expected = oracle.cases.find((entry: { id: string }) => entry.id === vector.id);
    expect(expected.oracle.name).toBe(vector.name);
    expect(observed.name).toBe(expected.oracle.name);
    expect(new Uint8Array(await observed.source.arrayBuffer())).toEqual(new Uint8Array(source));
  });
}
