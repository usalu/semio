import ts from "typescript";
import { scalarSource } from "./ifc-scalar-source-overlay.ts";

const eligible = /^(?:type SourcePlan =| *if\(allowLabel|  if\(allowTyped\)for|          if\(!equalIfcValue\(before,original\)|          try\{for\(const value of \[before|  const diffs:IfcDiff\[\]|    for\(const entity of snapshot.entities\)|    let visited=0;for)/u;

export function readableScalarSource(original: string): string {
  const source = scalarSource(original);
  const ast = ts.createSourceFile("source-edits.ts", source, ts.ScriptTarget.Latest, true);
  const printer = ts.createPrinter({ newLine: ts.NewLineKind.LineFeed, removeComments: true });
  const targets = new Map<number, ts.Node[]>();
  const lines = source.split("\n");
  function inspect(node: ts.Node) {
    if (ts.isStatement(node)) {
      const first = ast.getLineAndCharacterOfPosition(node.getStart(ast, false)).line;
      const last = ast.getLineAndCharacterOfPosition(node.end).line;
      if (first === last && eligible.test(lines[first]!)) {
        const statements = targets.get(first);
        if (statements) statements.push(node);
        else targets.set(first,[node]);
        return;
      }
    }
    node.forEachChild(inspect);
  }
  inspect(ast);
  if (targets.size !== 9) throw Error("Unexpected number of scalar formatting anchors: "+targets.size);
  for (const [index,nodes] of targets) {
    const indent = lines[index]!.match(/^ */)![0];
    lines[index] = nodes.map(node => printer.printNode(ts.EmitHint.Unspecified,node,ast))
      .join("\n").split("\n").map(line=>indent+line).join("\n");
  }
  return lines.join("\n");
}
