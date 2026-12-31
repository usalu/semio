import ts from "typescript";

const path = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/transverse-overlap.ts";
const source = ts.createSourceFile(path, await Bun.file(path).text(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const transform: ts.TransformerFactory<ts.SourceFile> = (context) => {
  const block = (statement: ts.Statement): ts.Block => ts.isBlock(statement) ? statement : ts.factory.createBlock([statement], true);
  const visit: ts.Visitor = (node) => {
    const n = ts.visitEachChild(node, visit, context);
    if (ts.isBlock(n)) return ts.factory.createBlock(n.statements, true);
    if (ts.isIfStatement(n)) return ts.factory.updateIfStatement(n, n.expression, block(n.thenStatement), n.elseStatement && (ts.isIfStatement(n.elseStatement) ? n.elseStatement : block(n.elseStatement)));
    if (ts.isForStatement(n)) return ts.factory.updateForStatement(n, n.initializer, n.condition, n.incrementor, block(n.statement));
    if (ts.isForOfStatement(n)) return ts.factory.updateForOfStatement(n, n.awaitModifier, n.initializer, n.expression, block(n.statement));
    if (ts.isForInStatement(n)) return ts.factory.updateForInStatement(n, n.initializer, n.expression, block(n.statement));
    if (ts.isWhileStatement(n)) return ts.factory.updateWhileStatement(n, n.expression, block(n.statement));
    return n;
  };
  return (node) => ts.visitNode(node, visit) as ts.SourceFile;
};
const result = ts.transform(source, [transform]);
const printed = ts.createPrinter().printFile(result.transformed[0]).replace(/^( +)/gm, (indent) => " ".repeat(indent.length / 2));
await Bun.write(path, printed);
result.dispose();
