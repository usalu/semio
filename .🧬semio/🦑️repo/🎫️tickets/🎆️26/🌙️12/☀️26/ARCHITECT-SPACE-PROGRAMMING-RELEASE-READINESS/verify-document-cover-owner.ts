/** 🪟 Verifies that the shell canvas calls the document library's real cover owner. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import ts from "typescript";

const path = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx");
const read = (file: string) => ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const canvas = read(path);
const importers = new Map<string, string>();
for (const node of canvas.statements) {
  if (!ts.isImportDeclaration(node) || !ts.isStringLiteral(node.moduleSpecifier)) continue;
  const bindings = node.importClause?.namedBindings;
  if (!bindings || !ts.isNamedImports(bindings)) continue;
  for (const binding of bindings.elements) importers.set(binding.name.text, node.moduleSpecifier.text);
}
const owner = importers.get("ShellDocumentSwitchCoverV1");
assert.ok(owner);
assert.equal(owner, importers.get("ShellDocumentLibraryV1"));
const library = read(resolve(dirname(path), owner));
const cover = library.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "ShellDocumentSwitchCoverV1");
assert.ok(cover?.getText().includes("DocumentSwitchCoverV1"));
assert.match(cover!.getText(), /giveUp=\{.*documentLibraryViewV1\.show\(\)/u);
assert.match(cover!.getText(), /covered=\{view\.shown/u);
console.log("The canvas resolves the live covered-document view and existing cancellation behavior.");
