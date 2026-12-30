import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
import { artifactReceiptLocationV1 } from "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";
import fixture from "./product-receipt-custody.json" with { type: "json" };

const producers = {
  "descriptor-emitter": { source: "../🖨️describe/🏗️component-build/🟦️.ts", authority: "this.invocation.capabilities", workspace: "this.repoRoot" },
  "component-model-head": { source: "../📦️model/🟦️.ts", authority: "options.invocation.capabilities", workspace: "options.workspace" },
} as const;

for (const row of fixture.cases) {
  const producer = producers[row.producer as keyof typeof producers];
  test(row.id + " records its product in the original machine workspace", () => {
    const held = resolve(fixture.heldRoot);
    const machine = resolve(fixture.machineRoot);
    const artifact = resolve(machine, row.artifact);
    const caller = { workspaceRoot: held, originalRoot: machine };
    expect(artifactReceiptLocationV1(caller, held, artifact, "products")).toEqual({ workspace: machine, path: artifact });

    const source = new URL(producer.source, import.meta.url);
    const tree = ts.createSourceFile(source.pathname, readFileSync(source, "utf8"), ts.ScriptTarget.Latest, true);
    const calls: ts.CallExpression[] = [];
    function collect(node: ts.Node): void {
      if (ts.isCallExpression(node)) calls.push(node);
      ts.forEachChild(node, collect);
    }
    collect(tree);

    const location = calls.find(call => call.expression.getText(tree) === "artifactReceiptLocationV1");
    expect(location?.arguments[0]?.getText(tree)).toBe(producer.authority);
    expect(location?.arguments[1]?.getText(tree)).toBe(producer.workspace);
    const binding = location?.parent;
    if (!binding || !ts.isVariableDeclaration(binding)) throw Error("Receipt location requires a local binding");
    const name = binding.name.getText(tree);

    const record = calls.find(call => call.expression.getText(tree) === "recordStoreContentV1");
    const options = record?.arguments[0];
    if (!options || !ts.isObjectLiteralExpression(options)) throw Error("Store recorder requires explicit receipt data");
    const properties = new Map(options.properties.filter(ts.isPropertyAssignment).map(property => [property.name.getText(tree), property.initializer]));
    expect(properties.get("workspaceRoot")?.getText(tree)).toBe(name + ".workspace");
    const paths = properties.get("paths");
    expect(paths && ts.isArrayLiteralExpression(paths) && paths.elements.map(path => path.getText(tree))).toEqual([name + ".path"]);
    const executables = properties.get("executablePaths");
    expect(Boolean(executables)).toBe(row.executable);
    if (executables && ts.isArrayLiteralExpression(executables)) {
      const entry = executables.elements[0];
      expect(entry && ts.isCallExpression(entry) && entry.arguments[0]?.getText(tree)).toBe(name + ".path");
    }
  });
}
