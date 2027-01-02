import { expect, test } from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import { readFileSync } from "node:fs";
import * as ids from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔘️definitions-action-ids-and-shell-brand/🟦️.ts";
import fixture from "./playback-action-contract.json";

test("media export action identifiers match the neutral contract in TypeScript and Rust", () => {
  const valid = new Ajv().compile({ type: "object", required: Object.keys(fixture), additionalProperties: false, properties: Object.fromEntries(Object.keys(fixture).map(key => [key, { type: "string", pattern: "^[a-zA-Z]+$" }])) });
  expect(valid(fixture)).toBe(true);
  const path = "🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs";
  const rust = readFileSync(path, "utf8");
  const source = ts.createSourceFile("ids.ts", readFileSync("🧰️framework/🔨️modules/🛂️manifest/🔘️definitions-action-ids-and-shell-brand/🟦️.ts", "utf8"), ts.ScriptTarget.Latest, true);
  const literals = new Map<string, string[]>();
  for (const statement of source.statements) if (ts.isVariableStatement(statement)) for (const declaration of statement.declarationList.declarations) if (ts.isIdentifier(declaration.name) && declaration.initializer && ts.isStringLiteral(declaration.initializer)) literals.set(declaration.name.text, [...(literals.get(declaration.name.text) ?? []), declaration.initializer.text]);
  for (const [name, expected] of Object.entries(fixture)) {
    expect((ids as Record<string, unknown>)[name]).toBe(expected);
    expect(literals.get(name)).toEqual([expected]);
    expect([...rust.matchAll(new RegExp(`pub const ${name}: &str = "([^"]+)";`, "g"))].map(match => match[1])).toEqual([expected]);
  }
});
