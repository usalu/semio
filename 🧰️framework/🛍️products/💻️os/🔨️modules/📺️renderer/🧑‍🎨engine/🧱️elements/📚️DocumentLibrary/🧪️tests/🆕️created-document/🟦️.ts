/** 🆕️ Law: a document a program created and kept in the browser opens when its maker asks for it by identity. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createCreatedDocumentsV1 } from "../../🚪️opening/🟦️.ts";

test("a created document opens by the identity its maker answers with, and an unknown identity opens nothing", async () => {
  const created = createCreatedDocumentsV1(), opened: string[] = [], open = async (key: string) => { opened.push(key); return true; };
  expect(await created.open("artifact-1", open)).toBe(false);
  created.keep("artifact-1", "key-1");
  expect([await created.open("artifact-1", open), await created.open("artifact-2", open), opened]).toEqual([true, false, ["key-1"]]);
});

test("keeping a created document records it, and the shell's open-by-identity asks for it when no listed file answers", () => {
  const shell = readFileSync(new URL("../../🪝️shell/🟦️.tsx", import.meta.url), "utf8"), host = readFileSync(new URL("../../../🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", import.meta.url), "utf8");
  expect(shell).toContain("createdDocuments.keep(documentId");
  expect(host).toContain("openCreatedBrowserDocumentV1(documentId)");
});
