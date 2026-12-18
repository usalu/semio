import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import ts from "typescript";
import { ArtifactRelativePathChangedErrorV1 } from "@semio-tech/framework-filesystem/observation/descriptor";
import rows from "./dependency-sync-retry-cases.json" with { type: "json" };

const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
let record: ts.ObjectLiteralExpression | undefined;
function inspect(node: ts.Node) {
  if (ts.isObjectLiteralExpression(node) && node.properties.some(member =>
    ts.isPropertyAssignment(member) && member.name.getText(source) === "purpose" &&
    ts.isStringLiteral(member.initializer) && member.initializer.text === "current-store-dependency-sync-retry")) record = node;
  node.forEachChild(inspect);
}
inspect(source);
if (!record) throw Error("Published dependency sync retry record required");
const emit = new Function("error", "attempts", "ArtifactRelativePathChangedErrorV1",
  ts.transpileModule("return " + record.getText(source), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 }
  }).outputText);

for (const row of rows) test(row.name, () => {
  const error = row.role ? new ArtifactRelativePathChangedErrorV1(row.role as "parent" | "child", row.leaf!) :
    Object.assign(Error(row.message), { role: "parent", leaf: "forged" });
  const result = JSON.parse(JSON.stringify(emit(error, 0, ArtifactRelativePathChangedErrorV1)));
  const database = new Database(":memory:");
  try {
    const independent = database.query("select json_extract(?1, '$.descriptor') descriptor, json_extract(?1, '$.attempt') attempt").get(JSON.stringify(result)) as { descriptor: string | null; attempt: number };
    expect(independent.descriptor === null ? null : JSON.parse(independent.descriptor)).toEqual(row.descriptor);
    expect(independent.attempt).toBe(1);
    expect(result.message).toBe(error.message);
  } finally { database.close(); }
});
