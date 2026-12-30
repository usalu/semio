import { afterAll, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "./ifc-zip-unicode-path.cases.json";
import schema from "./ifc-zip-unicode-path.schema.json";
import { prepareUnicodePathFixtures } from "./ifc-zip-unicode-path-fixtures.mjs";

const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-zip.ts");
const { openIfcZip, writeIfcZip } = await import(pathToFileURL(prototype).href);
const { directory, close } = await prepareUnicodePathFixtures(process.env.IFC_UNICODE_PATH_CAPTURE_DIR ?? process.env.IFC_CAPTURE_DIR);
afterAll(close);
const source = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"));
const oracle = JSON.parse(await readFile(join(directory, "unicode-path-oracle.json"), "utf8"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

test("Unicode Path fixture conforms to schema", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  expect(new Set(fixture.cases.map(vector => vector.id)).size).toBe(fixture.cases.length);
  expect(oracle.sourceSha256).toBe(sha(source));
});
for (const vector of fixture.cases) {
  test("IFCZIP Unicode Path: " + vector.id, async () => {
    const bytes = await readFile(join(directory, vector.id + ".ifczip"));
    const record = oracle.cases.find((entry: { id: string }) => entry.id === vector.id);
    expect(record.archiveSha256).toBe(sha(bytes));
    if ("pythonName" in vector) expect(record.oracle.name).toBe(vector.pythonName);
    else expect(record.oracle.error).toBe(vector.pythonError);
    const member = openIfcZip(new Blob([bytes]));
    if (!vector.accepted) {
      if (vector.id.startsWith("bom-")) await expect(member).rejects.toThrow("filename starts with U+FEFF");
      else await expect(member).rejects.toThrow();
      return;
    }
    const observed = await member;
    expect(observed.name).toBe(vector.name);
    expect(new Uint8Array(await observed.source.arrayBuffer())).toEqual(new Uint8Array(source));
  });
}

test("archive writer rejects leading U+FEFF in a member name", async () => {
  await expect(writeIfcZip(new Blob([source]), "\uFEFFmodel.ifc")).rejects.toThrow("root .ifc filename");
});
