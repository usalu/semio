import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import React from "react";
import { renderToString } from "react-dom/server";
import { presentValueFormsV1, presentValuesStateV1, useSeededStagedArgsV1 } from "../../🟦️.ts";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";

test("the shell supplies the shown pane and command forms with a callable owner source", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const path = new URL("../../../🧩️shell-core-state/🟦️.ts", import.meta.url);
  const file = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const wanted = new Set(["presentValueSourceFor", "presentValueForms", "actionPaneStagedArgsByKey", "commandStagedArgsByCommandId"]);
  const declarations = new Map<string, ts.VariableDeclaration>();
  const visit = (node: ts.Node): void => { if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && wanted.has(node.name.text)) declarations.set(node.name.text, node); ts.forEachChild(node, visit); };
  visit(file);
  expect(declarations.size).toBe(wanted.size);
  const source = ts.transpileModule([...wanted].map((name) => `const ${declarations.get(name)!.getText(file)};`).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
  const db = new Database(":memory:");
  for (const row of fixture.cases) {
    const registry = presentValueFormsV1({});
    const hide = registry.show(row.kind as "pane" | "command", "copy", "placeNextCopy");
    const session = row.session ? { pluginId: "nest", instanceId: 7, app: { id: "2d", dialect: row.artifact ? { artifactKind: "sheet" } : {} } } : null;
    const loadedPlugins = row.handle ? [{ handle: { pluginId: "nest", readDecodedState: async () => ({}) } }] : [];
    const staged = { copy: { typed: "kept" } };
    const run = new Function("useCallback", "session", "loadedPlugins", "presentValueFormsV1", "scope", "useSeededStagedArgsV1", "typedActionPaneArgsByKey", "typedCommandArgsByCommandId", `${source}\nreturn { actionPaneStagedArgsByKey, commandStagedArgsByCommandId };`);
    let actual: any;
    const App = () => { actual = run((fn: unknown) => fn, session, loadedPlugins, () => registry, {}, useSeededStagedArgsV1, staged, staged); return null; };
    expect(() => renderToString(React.createElement(App)), row.id).not.toThrow();
    const result = row.kind === "pane" ? actual.actionPaneStagedArgsByKey : actual.commandStagedArgsByCommandId;
    const expected = db.query<{ pending: number }, [number, number, number]>("select (?1 and ?2 and ?3) pending").get(Number(row.session), Number(row.handle), Number(row.artifact))!.pending === 1;
    expect(presentValuesStateV1(result.copy) === "pending", row.id).toBe(expected);
    expect(expected, row.id).toBe(row.pending);
    expect(result.copy.typed, row.id).toBe("kept");
    hide();
  }
  db.close();
});
