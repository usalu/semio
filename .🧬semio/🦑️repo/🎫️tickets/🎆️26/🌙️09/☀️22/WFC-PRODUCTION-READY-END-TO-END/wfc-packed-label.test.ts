import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import Ajv from "ajv";
import cases from "./wfc-packed-label-cases.json" with { type: "json" };
import schema from "./wfc-packed-label-cases.schema.json" with { type: "json" };
import { packedLabelsV1, packedDescriptorPathV1 } from "./wfc-packed-label.ts";

test("packed labels use complete dialect and editor identity", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases.paths) expect(packedDescriptorPathV1(row.release ?? undefined)).toBe(row.expected);
  expect(() => packedDescriptorPathV1("../other")).toThrow();
  for (const row of cases.queries) expect(packedLabelsV1(cases.descriptor, row.variant, row.example)).toEqual(row.expected);
  expect(() => packedLabelsV1(cases.descriptor, "wfc2d", "missing")).toThrow();
  expect(() => packedLabelsV1(cases.descriptor, "unknown", "shared")).toThrow();
  const duplicate = structuredClone(cases.descriptor); duplicate.manifest.examples.push(duplicate.manifest.examples[0]);
  expect(() => packedLabelsV1(duplicate, "wfc2d", "shared")).toThrow();
  const missing = structuredClone(cases.descriptor); delete (missing.manifest.apps[0].tools[0].label.native as Partial<{de: string}>).de;
  expect(() => packedLabelsV1(missing, "wfc2d", "shared")).toThrow();
  const duplicateTool = structuredClone(cases.descriptor); duplicateTool.manifest.apps[0].tools.push(duplicateTool.manifest.apps[0].tools[0]);
  expect(() => packedLabelsV1(duplicateTool, "wfc2d", "shared")).toThrow();
  const wrongDialect = structuredClone(cases.descriptor); wrongDialect.manifest.examples[0].dialect.standard = "2";
  expect(() => packedLabelsV1(wrongDialect, "wfc2d", "shared")).toThrow();
  const duplicateApp = structuredClone(cases.descriptor); duplicateApp.manifest.apps.push(duplicateApp.manifest.apps[0]);
  expect(() => packedLabelsV1(duplicateApp, "wfc2d", "shared")).toThrow();
});

test.if(!!process.env.WFC_LABEL_ORACLE && !!process.env.WFC_LABEL_ROOT)("pinned Pages descriptor agrees with SQLite oracle", () => {
  const root = process.env.WFC_LABEL_ROOT!;
  const digest = (value: Uint8Array) => createHash("sha256").update(value).digest("hex");
  const receipt = readFileSync(join(root, ".semio-site.json"));
  expect(digest(receipt)).toBe("c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b");
  const path = "🔌️plugin-modules/🀄️wfc/🔣️.json";
  const entries = JSON.parse(receipt.toString()).files.filter((item: {path:string}) => item.path === path);
  expect(entries).toHaveLength(1);
  const bytes = readFileSync(join(root, path));
  expect(bytes.length).toBe(entries[0].bytes); expect(digest(bytes)).toBe(entries[0].sha256);
  const descriptor = JSON.parse(bytes.toString());
  for (const row of JSON.parse(readFileSync(process.env.WFC_LABEL_ORACLE!, "utf8"))) expect(packedLabelsV1(descriptor, row.variant, row.example)).toEqual(row.expected);
});
