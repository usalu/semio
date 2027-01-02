import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { types } from "@bytecodealliance/jco";
import ts from "typescript";

const [baseline, stage] = process.argv.slice(2);
const schema = JSON.parse(await readFile(new URL("./picker-wit-bindings.json", import.meta.url), "utf8"));

/** 🔍️ Collects records from the actual host bindings emitted by jco. */
async function records(path) {
  const generated = await types(path, { worldName: "actor", name: "block-picker", strict: true });
  const result = new Map();
  for (const [file, bytes] of Object.entries(generated)) {
    assert.ok(file.endsWith(".d.ts"));
    const source = ts.createSourceFile(file, new TextDecoder().decode(bytes), ts.ScriptTarget.Latest, true);
    assert.deepEqual(source.parseDiagnostics, []);
    for (const node of source.statements) {
      if (!ts.isInterfaceDeclaration(node) || !node.name.text.startsWith("OriginalMedia")) continue;
      assert.ok(!result.has(node.name.text), node.name.text);
      result.set(node.name.text, Object.fromEntries(node.members.map(field => {
        assert.ok(ts.isPropertySignature(field) && field.type);
        const kind = field.type.getText(source);
        const optional = Boolean(field.questionToken) || kind.endsWith(" | undefined");
        return [field.name.getText(source), { kind: kind.replace(/ \| undefined$/, ""), optional }];
      })));
    }
  }
  return result;
}

const old = await records(baseline);
const next = await records(stage);
for (const [record, columns] of Object.entries(schema.records)) {
  const value = next.get(record);
  assert.ok(value, record);
  for (const [field, expected] of Object.entries(columns)) assert.deepEqual(value[field], expected, record + "." + field);
}
for (const [record, fields] of Object.entries(schema.absentFromBaseline)) {
  for (const field of fields) assert.ok(!Object.hasOwn(old.get(record) ?? {}, field), record + "." + field);
}
assert.deepEqual(next.get("OriginalMediaCommit"), old.get("OriginalMediaCommit"));
console.log("jco generated and TypeScript parsed the live and staged actor bindings");
