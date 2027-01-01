/** 🚧️ With the browser library no menu entry, shortcut or palette command about documents reaches the folder store: the lists and rename lead to the library, and every entry of the folder store refuses. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { boundOpenRefusedV1, documentViewRoutesV1, folderListedDocumentV1, folderStoreRefusedV1, lastPictureShownHereV1, oldDocumentBarShownV1 } from "../🟦️.ts";
import { LOCAL_DOCUMENT_COMMANDS_V1 } from "../../🟦️.ts";

const host = join(import.meta.dirname, "../../..");
const source = (...path: string[]) => readFileSync(join(host, ...path), "utf8");
const sources = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap((entry) => entry.isDirectory() ? (entry.name.endsWith("tests") ? [] : sources(join(directory, entry.name))) : /\.tsx?$/u.test(entry.name) ? [join(directory, entry.name)] : []);

describe("documents of a page with the browser library", () => {
  for (const [key, command] of Object.entries(LOCAL_DOCUMENT_COMMANDS_V1).filter(([key]) => key !== "save")) {
    it(`${command.id} leads to the library`, async () => {
      const reached: string[] = [];
      const views = documentViewRoutesV1({ library: true, folderList: () => void reached.push("folder"), folderRename: async () => void reached.push("folder"), libraryList: () => void reached.push("library"), libraryRename: () => void reached.push("library") });
      if (key === "rename") await views.rename();
      else views.show();
      expect(reached).toEqual(["library"]);
    });
  }

  it("keeps every command of the list on those two ways", () => {
    const commands = source("🔎️command-bar", "🔸️command", "🟦️.tsx");
    expect(Object.keys(LOCAL_DOCUMENT_COMMANDS_V1).sort()).toEqual(["recent", "rename", "save"]);
    expect(commands).toContain('documentCommand === "recent") documentTransferRef.current.showDocuments()');
  });

  it("opens the folder dialog from nowhere but the routed ways", () => {
    const openers = sources(host).filter((file) => /setDocumentsView\(\{/u.test(readFileSync(file, "utf8")));
    expect(openers.map((file) => file.slice(host.length + 1))).toEqual([join("📤️document-transfer-tabs", "🔸️document-transfer-ref", "🟦️.tsx")]);
    expect(source("📤️document-transfer-tabs", "🔸️document-transfer-ref", "🟦️.tsx").match(/setDocumentsView\(\{/gu)).toHaveLength(2);
  });

  it("refuses every entry of the folder store, and only there", () => {
    expect(folderStoreRefusedV1(true, "x")).toBe(true);
    expect(folderStoreRefusedV1(false, "x")).toBe(false);
    for (const [entry, file] of [["writeLocalDocumentRef", ["🛂️directory-route", "🔶️catalog", "🟦️.ts"]], ["recordLocalCatalogRef", ["🛂️directory-route", "🔶️catalog", "🟦️.ts"]], ["openKeptFile", ["📤️document-transfer-tabs", "🔶️scope", "🟦️.tsx"]], ["keepFolderDocument", ["📤️document-transfer-tabs", "🔶️scope", "🟦️.tsx"]]] as const) {
      expect(source(...file)).toContain(`folderStoreRefusedV1(documentLibraryModeV1(${entry.endsWith("Ref") ? "" : "core."}localDataDir), "${entry}")`);
    }
  });

  it("never shows the old document bar, the last picture of the folder store or believes the folder list", () => {
    expect([oldDocumentBarShownV1(true, true, false), oldDocumentBarShownV1(false, true, false), oldDocumentBarShownV1(false, true, true), oldDocumentBarShownV1(false, false, false)]).toEqual([false, true, false, false]);
    expect([lastPictureShownHereV1(true, true), lastPictureShownHereV1(false, true), lastPictureShownHereV1(false, false)]).toEqual([false, true, false]);
    const listed = [{ documentId: "old" }];
    expect([folderListedDocumentV1(true, listed, "old"), folderListedDocumentV1(false, listed, "old")]).toEqual([undefined, listed[0]]);
    const shell = source("🟦️.tsx");
    for (const call of ["oldDocumentBarShownV1(", "lastPictureShownHereV1(", "libraryRecoveryV1("]) expect(shell).toContain(call);
    const scope = source("📤️document-transfer-tabs", "🔶️scope", "🟦️.tsx");
    expect(scope).toMatch(/const (\w+) = documentLibraryModeV1\(core\.localDataDir\);\s*const kept = folderListedDocumentV1\(\1, core\.localCatalogRef\.current\.documents, documentId\);/u);
  });

  it("ignores an older folder record for the same document when taking over a browser writer", () => {
    const scope = source("📤️document-transfer-tabs", "🔶️scope", "🟦️.tsx");
    const start = scope.indexOf("const keepOrReattachProgramDocument");
    const end = scope.indexOf("const stillKept", start);
    expect(start >= 0 && end > start).toBe(true);
    expect(scope.slice(start, end)).toContain("folderListedDocumentV1(documentLibraryModeV1(core.localDataDir), core.localCatalogRef.current.documents, identity.parent_document_id)");
  });

  it("refuses opening a file into a link with a sentence in both languages instead of failing after the pick", () => {
    expect(boundOpenRefusedV1(false, true, "en")).toBeNull();
    expect(boundOpenRefusedV1(true, false, "en")).toBeNull();
    expect(boundOpenRefusedV1(true, true, "en")).toMatch(/cannot be linked/u);
    expect(boundOpenRefusedV1(true, true, "de")).toMatch(/nicht verknüpft/u);
    const scope = source("📤️document-transfer-tabs", "🔶️scope", "🟦️.tsx");
    const start = scope.indexOf("const openNaturalFile =");
    const picker = scope.indexOf("requestFileSelectionV1(", start);
    expect(start >= 0 && picker > start).toBe(true);
    expect(scope.slice(start, picker)).toContain("boundOpenRefusedV1(library, bind !== null && bind.captureAction === undefined, uiLocaleRef.current)");
    expect(scope.slice(start, picker)).toContain("if (refused !== null) return");
  });
});
