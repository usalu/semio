import { expect, test } from "bun:test";
import ts from "typescript";
import { readFileSync } from "node:fs";
import { closureLiteralSitesV1 } from "../🟦️.ts";

test("captures imports from TSX as parsed by TypeScript", () => {
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx";
  const source = readFileSync(path, "utf8");
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX) as ts.SourceFile & { parseDiagnostics: readonly ts.Diagnostic[] };
  expect(tree.parseDiagnostics).toHaveLength(0);
  expect(closureLiteralSitesV1(path, source).length).toBeGreaterThan(0);
  expect(closureLiteralSitesV1("component.tsx", "import {x} from \"./x\"; export const view = <div>{x}</div>;").map(row => row.specifier)).toContain("./x");
});

test("captures keyed renderer controls with shared border props", () => {
  const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
  for (const file of ["🕸️NodeGraph/🪄️catalogue-spotlight/🟦️.tsx", "🏛️ShellHost/🌐️locale-picker/🟦️.tsx", "✏️TextEditor/🟦️.tsx"]) {
    const path = root + file;
    expect(closureLiteralSitesV1(path, readFileSync(path, "utf8")).length).toBeGreaterThan(0);
  }
});
