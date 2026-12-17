import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import fixture from "./prototype-freshness.json" with { type: "json" };

test("prepared activation freshness uses only the captured component owner", () => {
 const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
 const tree = ts.createSourceFile("activation.ts", source, ts.ScriptTarget.Latest, true);
 const declaration = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "preparedActivationComponentSourceRootV1");
 if (!declaration) throw Error("Prepared component freshness helper missing");
 const code = ts.transpileModule(declaration.getText(tree).replace(/^export /u, "") + ";return preparedActivationComponentSourceRootV1;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
 const alternate = fixture.alternate, root = "/cut";
 const prototype = { pluginId: alternate.pluginId, manifest: alternate.cratePath + "/Cargo.toml" };
 const componentStageTargetV1 = (sourceRoot: string, manifest: string, selected: unknown) => {
  expect(sourceRoot).toBe(root);
  expect(manifest).toBe(prototype.manifest);
  expect(selected).toBe(prototype);
  return { ...alternate, ownerRoot: join(root, fixture.owner) };
 };
 const componentOwnerRootV1 = (cratePath: string) => {
  expect(cratePath).toBe(fixture.standard.cratePath);
  return "hub/stdio";
 };
 const run = new Function("join", "componentStageTargetV1", "componentOwnerRootV1", code)(join, componentStageTargetV1, componentOwnerRootV1);
 const database = new Database(":memory:");
 try {
  for (const row of fixture.cases) {
   const target = { ...fixture[row.target as "standard" | "alternate"], ...row.changes };
   const [expected] = database.query("select case when ?1 != ?2 then ?3 when ?4 = ?5 and ?6 = ?7 and ?8 = ?9 then ?10 else null end")
    .values(target.pluginId, alternate.pluginId, "/cut/hub/stdio", target.packageId, alternate.packageId, target.packageName, alternate.packageName, target.cratePath, alternate.cratePath, "/cut/hub/office/xlsx")[0]!;
   expect(expected, row.name).toBe(row.root);
   if (expected === null) expect(() => run(root, target, prototype), row.name).toThrow("disagrees");
   else expect(run(root, target, prototype), row.name).toBe(expected);
  }
 } finally { database.close(); }
});
