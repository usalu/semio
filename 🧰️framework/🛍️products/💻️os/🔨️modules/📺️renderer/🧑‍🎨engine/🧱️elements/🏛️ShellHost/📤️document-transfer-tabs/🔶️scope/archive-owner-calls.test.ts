import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import ts from "typescript";

test("archive reads supply the current owner predicate", () => {
  const paths = [new URL("./🟦️.tsx", import.meta.url), new URL("../../🗄️shell-uri-documents/🔸️open-document/🟦️.ts", import.meta.url)];
  for (const path of paths) {
    const source = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, path.pathname.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
    let calls = 0;
    let attachedReads = 0;
    const visit = (node: ts.Node) => {
      if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "readOwnedDocumentArchiveV1") {
        calls++;
        expect(node.arguments.length).toBeGreaterThanOrEqual(5);
        expect(node.arguments[4]!.getText(source)).not.toBe("undefined");
        expect(node.arguments[4]!.getText(source)).not.toBe("owned.verifyExisting");
        if (node.arguments[0]?.getText(source) === "owned.handle" && node.arguments[1]?.getText(source) === "entry") {
          attachedReads++;
          expect(node.arguments[4]!.getText(source)).toBe("heldArchive");
          expect(node.arguments[5]?.getText(source)).toBe("signal");
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
    expect(calls).toBeGreaterThan(0);
    if (path.pathname.endsWith(".tsx")) expect(attachedReads).toBe(2);
  }
});

test("transfer archive reads retain owner, signal and read-only intent", () => {
  const path = new URL("./🟦️.tsx", import.meta.url);
  const source = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const attached: string[][] = [], detached: string[][] = [];
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression)) {
      if (node.expression.text === "readOwnedDocumentArchiveV1") attached.push(node.arguments.slice(4).map((arg) => arg.getText(source)));
      if (node.expression.text === "readDetachedDocumentArchiveV1") detached.push(node.arguments.slice(3).map((arg) => arg.getText(source)));
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  expect(attached).toEqual([
    ["heldArchive", "signal", "owned.verifyExisting === true"],
    ["heldArchive", "signal", "owned.verifyExisting === true"],
    ["() => held() && heldArchive()", "task.signal"],
    ["heldArchive", "task.signal"],
    ["() => owner() && saved.heldArchive()", "task.signal"],
  ]);
  expect(detached).toEqual([["task.signal", "detachedHeld"], ["task.signal", "heldArchive"]]);
});
