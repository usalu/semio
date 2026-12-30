import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { Writer } from "protobufjs/minimal";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, documentArchiveEncodedLength, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { archiveExcessV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🧮️archive.ts";
const elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
function admissionCalls(source: string, name: string) {
  const tree = ts.createSourceFile(source, readFileSync(source, "utf8"), ts.ScriptTarget.Latest, true), calls: string[] = [];
  const scan = (node: ts.Node): void => { if (ts.isCallExpression(node)) calls.push(node.expression.getText(tree)); ts.forEachChild(node, scan); };
  const visit = (node: ts.Node): void => {
    if (ts.isFunctionDeclaration(node) && node.name?.text === name && node.body) scan(node.body);
    else if (ts.isVariableDeclaration(node) && node.name.getText(tree) === name && node.initializer) scan(node.initializer);
    else ts.forEachChild(node, visit);
  };
  visit(tree);
  return calls;
}
for (const [file, name] of [
  ["🛠️ShellHelpers/💾️saved-state/📏️document-size/🧮️archive.ts", "archiveExcessV1"],
  ["🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts", "loadDocumentArchive"],
] as const) {
  test(`${name} measures framed archive bytes without serializing`, () => {
    const calls = admissionCalls(`${elements}/${file}`, name);
    expect(calls).toContain("documentArchiveEncodedLength");
    expect(calls).not.toContain("encodeDocumentArchiveBytes");
  });
}
test("measured extent matches protobuf framing without touching bodies and retains the cap", () => {
  for (const n of [0, 1, 127, 128, 16383, 16384]) { const pack = new Uint8Array(n), spr = new Uint8Array(3), archive = { parent_pack: pack, parent_spr: spr, members: [] }; const oracle = Writer.create().uint32(1).bytes(pack).bytes(spr).uint32(0).finish().length; expect(documentArchiveEncodedLength(archive)).toBe(oracle); expect(encodeDocumentArchiveBytes(archive).length).toBe(oracle); }
  const lengthOnly = (length: number) => new Proxy([] as number[], { get(_target, key) { if (key === "length") return length; throw Error("payload read"); } });
  const width = (n: number) => { let w = 1; while (n >= 128) { n = Math.floor(n / 128); w++; } return w; };
  let body = DOCUMENT_ARCHIVE_MAXIMUM_BYTES; while (1 + 1 + width(body) + body + 1 !== DOCUMENT_ARCHIVE_MAXIMUM_BYTES) body--;
  const archive: DocumentArchivePack = { parent_pack: [], parent_spr: lengthOnly(body), members: [] };
  expect(documentArchiveEncodedLength(archive)).toBe(DOCUMENT_ARCHIVE_MAXIMUM_BYTES);
  expect(archiveExcessV1(archive, DOCUMENT_ARCHIVE_MAXIMUM_BYTES)).toBeNull();
  const oversized = { ...archive, parent_spr: lengthOnly(body + 1) };
  expect(documentArchiveEncodedLength(oversized)).toBe(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1);
  expect(archiveExcessV1(oversized, DOCUMENT_ARCHIVE_MAXIMUM_BYTES)).toEqual({ part: "document", bytes: DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1, maximumBytes: DOCUMENT_ARCHIVE_MAXIMUM_BYTES });
  expect(() => encodeDocumentArchiveBytes(oversized)).toThrow("fixed byte authority");
  const malformed: DocumentArchivePack = { parent_pack: [], parent_spr: [], members: [null as never] };
  expect(() => documentArchiveEncodedLength(malformed)).toThrow();
  expect(() => encodeDocumentArchiveBytes(malformed)).toThrow();
});
