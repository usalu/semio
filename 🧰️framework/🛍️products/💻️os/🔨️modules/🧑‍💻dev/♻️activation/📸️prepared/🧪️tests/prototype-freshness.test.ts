import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import { preparedSourceOwnerRootV1 } from "../📋️held-policy.ts";
import fixture from "./prototype-freshness.json" with { type: "json" };

test("prepared activation freshness uses only the captured component owner", () => {
 const alternate = { ...fixture.alternate, directoryName: "stdio-office" }, standard = { ...fixture.standard, directoryName: "stdio" };
 const source = { ...alternate, packageName: "office-production", cratePath: fixture.owner + "/🧩️component/📦️packages/🦀️rust" };
 const prototype = { pluginId: source.pluginId, componentPackageId: source.packageId, productionPackage: source.packageName, alternatePackage: alternate.packageName, manifest: alternate.cratePath + "/Cargo.toml" };
 const database = new Database(":memory:");
 try {
  for (const row of fixture.cases) {
   const target = { ...(row.target === "standard" ? standard : alternate), ...row.changes };
   const captured = row.target === "standard" ? standard : source;
   const [accepted] = database.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and (?7 = ?8 or (?9 = ?10 and ?11 = ?12 and ?13 = ?14 and ?15 = ?16 and ?17 = ?18 and instr(?7, ?19 || '/') = 1))")
    .values(target.pluginId, captured.pluginId, target.packageId, captured.packageId, target.directoryName, captured.directoryName, target.cratePath, captured.cratePath, prototype.pluginId, captured.pluginId, prototype.componentPackageId, captured.packageId, prototype.productionPackage, captured.packageName, prototype.alternatePackage, target.packageName, prototype.manifest, target.cratePath + "/Cargo.toml", fixture.owner)[0]!;
   expect(Boolean(accepted), row.name).toBe(row.root !== null);
   if (!accepted) expect(() => preparedSourceOwnerRootV1(target, captured, prototype), row.name).toThrow();
   else expect(join("/cut", preparedSourceOwnerRootV1(target, captured, prototype)), row.name).toBe(row.root!);
  }
  const composition = { ...alternate, cratePath: fixture.composition.cratePath };
  expect(join("/cut", preparedSourceOwnerRootV1(composition, source, { ...prototype, manifest: composition.cratePath + "/Cargo.toml" }))).toBe(fixture.composition.root);
  expect(() => preparedSourceOwnerRootV1(alternate, source, { ...prototype, manifest: "hub/other/Cargo.toml" })).toThrow();
  expect(() => preparedSourceOwnerRootV1({ ...source, packageName: "forged" }, source)).toThrow();
  expect(() => preparedSourceOwnerRootV1({ ...source, directoryName: "forged" }, source, prototype)).toThrow();
 } finally { database.close(); }
 const sourceText = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
 const tree = ts.createSourceFile("activation.ts", sourceText, ts.ScriptTarget.Latest, true);
 const calls: ts.CallExpression[] = [];
 const visit = (node: ts.Node) => { if (ts.isCallExpression(node) && node.expression.getText(tree) === "preparedSourceOwnerRootV1") calls.push(node); ts.forEachChild(node, visit); };
 visit(tree);
 expect(calls).toHaveLength(1);
 expect(calls[0]!.arguments.map(arg => arg.getText(tree))).toEqual(["target", "source", "prototype"]);
 expect(calls[0]!.parent.getText(tree)).toBe("join(cut.sourceRoot,preparedSourceOwnerRootV1(target,source,prototype))");
});
