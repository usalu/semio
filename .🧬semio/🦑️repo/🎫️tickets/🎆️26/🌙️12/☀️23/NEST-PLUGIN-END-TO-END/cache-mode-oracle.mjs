import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import Ajv from "ajv";
import ts from "typescript";

const root = resolve(import.meta.dirname, "../../../../../../..");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const launch = `${library}/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts`;
const compiler = `${library}/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`;
const cases = JSON.parse(readFileSync(resolve(root, `${library}/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🧪️tests/🧫️fixtures/mode-handoff.json`)));

test("the supplied environment determines both sealing and handoff", () => {
  const valid = new Ajv().compile({type:"array",items:{type:"object",required:["ambient","selected","mode"],properties:{ambient:{type:["string","null"]},selected:{type:["string","null"]},mode:{enum:["local","fleet"]}},additionalProperties:false}});
  assert.ok(valid(cases));
  for (const row of cases) assert.equal(row.selected === "off" ? "local" : "fleet", row.mode);
  const calls = path => {
    const source = ts.createSourceFile(path, readFileSync(resolve(root, path), "utf8"), ts.ScriptTarget.Latest, true);
    assert.equal(source.parseDiagnostics.length, 0);
    const found = [];
    const visit = n => { if (ts.isCallExpression(n)) found.push(n.getText(source)); ts.forEachChild(n, visit); };
    visit(source);
    return found;
  };
  assert.ok(calls(launch).includes("unitCacheModeV1(environment)"));
  assert.ok(calls(compiler).includes("wrapperEnvironment(unitCacheRootV1(opened.root),nativeEnvironment)"));
});
