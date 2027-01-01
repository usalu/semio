import {expect, test} from "bun:test";
import Ajv from "ajv";
import {getNodeValue, parseTree, type Node, type ParseError} from "jsonc-parser";
import {energyModel} from "./acceptance/files.ts";
import schema from "./native-json-refusal.schema.json";

const law = await Bun.file(energyModel("editor", "tests", "natural-file-law", "native-json-refusal.json")).json();
const nativeSchema = await Bun.file(energyModel("schema", "snapshot", ".json")).json();

function duplicateKeys(node: Node): boolean {
  const members = node.children ?? [];
  if (node.type === "object") {
    const names = members.map(property => property.children?.[0]?.value);
    if (new Set(names).size !== names.length) return true;
  }
  return members.some(duplicateKeys);
}

test("independent JSON parsing separates malformed input, foreign roots, and incomplete models", () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
  for (const row of law.cases) {
    const errors: ParseError[] = [];
    const tree = parseTree(row.text.replace(/^\uFEFF/u, ""), errors, {disallowComments: true});
    const malformed = errors.length > 0 || !tree || duplicateKeys(tree);
    expect(malformed).toBe(row.code === "energy.import.malformed-json");
    if (malformed || !tree) continue;
    if (row.code === "energy.import.not-energy-json") {
      expect(tree.type).not.toBe("object");
      continue;
    }
    const document = getNodeValue(tree);
    if (document.schema === "energy.model") {
      expect(nativeSchema.required.some((field: string) => !Object.hasOwn(document, field))).toBe(true);
    } else {
      expect(Object.keys(document.Building)).toEqual([]);
    }
  }
});
