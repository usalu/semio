/** 🚢️ The shell, never the program, performs the document transfer verbs of a declared command. */
import { expect, test } from "bun:test";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID } from "@semio-tech/framework";
import { performShellOwnedTransferV1 } from "../🟦️.ts";

const recorder = () => {
  const calls: string[] = [];
  return { calls, transfer: { exportDocumentArchive: () => calls.push("export"), importDocumentArchive: () => calls.push("import"), saveNaturalFile: () => calls.push("save"), openNaturalFile: () => calls.push("open") } };
};

test("each shell-owned transfer verb runs exactly its own transfer", () => {
  for (const [verb, call] of [[EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, "export"], [IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, "import"], [SAVE_ARTIFACT_FILE_ACTION_ID, "save"], [OPEN_ARTIFACT_FILE_ACTION_ID, "open"]] as const) {
    const { calls, transfer } = recorder();
    expect(performShellOwnedTransferV1(verb, transfer)).toBe(true);
    expect(calls).toEqual([call]);
  }
});

test("any other command, including object prototype names, stays with the program", () => {
  for (const verb of ["addNode", "toString", "constructor", ""]) {
    const { calls, transfer } = recorder();
    expect(performShellOwnedTransferV1(verb, transfer)).toBe(false);
    expect(calls).toEqual([]);
  }
});

test("the declared Save command carries only an explicit valid transport id", () => {
  const calls: unknown[] = [];
  const { transfer } = recorder();
  const owned = Object.freeze({ plugin: "ifc", instance: 11 });
  const targets = { ...transfer, saveNaturalFile: (owner?: typeof owned, id?: string) => calls.push({ owner, id }) };
  expect(performShellOwnedTransferV1(SAVE_ARTIFACT_FILE_ACTION_ID, targets, { transportId: "ifczip" }, owned)).toBe(true);
  expect(performShellOwnedTransferV1(SAVE_ARTIFACT_FILE_ACTION_ID, targets, {}, owned)).toBe(true);
  for (const transportId of [null, undefined, "", 42, "a/b", "ZIP", "ifczip\n", "a".repeat(33)]) {
    expect(performShellOwnedTransferV1(SAVE_ARTIFACT_FILE_ACTION_ID, targets, { transportId }, owned)).toBe(false);
  }
  expect(calls).toEqual([{ owner: owned, id: "ifczip" }, { owner: owned, id: undefined }]);
});
