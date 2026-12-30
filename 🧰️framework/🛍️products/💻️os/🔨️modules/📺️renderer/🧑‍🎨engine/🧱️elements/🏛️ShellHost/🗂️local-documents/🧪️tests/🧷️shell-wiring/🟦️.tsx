/** 🧷️ The shell keeps, renames, names and titles documents: its document actions over the start document the autosave
 * holds, and the mounts of the list, the name and the page title. @see ../../🟦️.tsx */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { encodeDocumentArchiveBytes } from "../../../../../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";
import { buildScopeState } from "../../../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import { currentDocumentNameV1 } from "../../🟦️.ts";
import fixture from "./🔣️.json";

const { start } = fixture;
const bytes = (value: string) => [...new TextEncoder().encode(value)];
const archive = { parent_pack: bytes(start.documentId), parent_spr: bytes(start.content), members: [] };

function shell() {
  const app = { id: start.appId, role: "editor", controllerId: "c", io: { artifactSchema: start.schema }, windowKinds: [{ id: "w" }] };
  const handle = { pluginId: start.pluginId, readAppDocumentIdentity: async () => ({ parent_document_id: start.documentId }), readAppDocumentArchive: async () => archive };
  const session = { pluginId: start.pluginId, instanceId: 1, app, viewState: {} };
  const open = new Map<string, unknown>([[start.documentId, { documentId: start.documentId, clientInstanceId: "autosave", plugin: handle, session, openingReference: {}, persistenceBindings: [], persistence: { writable: true } }]]);
  const catalog: { current: { documents: Record<string, unknown>[] } } = { current: { documents: [] } };
  const written: string[] = [];
  const notices: string[] = [];
  const core = {
    hostMode: false, localDataDir: "/data", uiLocale: "en", uiLocaleRef: { current: "en" }, uiTerminology: "default",
    loadedPlugins: [{ handle, manifest: { apps: [app] } }], loadedPluginsRef: { current: [{ handle, manifest: { apps: [app] } }] },
    session, sessionRef: { current: session }, resolveSyncTargetSession: () => session,
    showTransientNoticeRef: { current: (_: string, __: string, code: string) => void notices.push(code) },
    documentTransfersRef: { current: new Map() }, documentTransferTasksRef: { current: null }, taskManagerListenersRef: { current: new Set() }, documentTransferFlightRef: { current: false }, pluginOpInFlightRef: { current: new Set() },
    openDocumentSessionsRef: { current: open }, localCatalogRef: catalog,
    documentAttachmentLane: () => ({ drain: async () => {} }),
    closeDocumentRef: { current: (documentId: string) => void open.delete(documentId) },
    openKeptDocumentRef: { current: async () => false },
    openDocumentRef: { current: async () => ({ runtimeKey: start.documentId, clientInstanceId: "kept" }) },
    persistProgramDocumentRef: { current: null as unknown },
    writeLocalDocumentRef: { current: async (admission: { archive: Uint8Array }) => !open.has(start.documentId) && (written.push(new TextDecoder().decode(admission.archive)), true) },
    recordLocalCatalogRef: { current: async (mutation: unknown) => (catalog.current = { documents: [documentOf(mutation)] }) },
  };
  const scope = buildScopeState({ core: { ...core, scope: { ownsPage: false }, backboneWorkerRef: { current: null }, openKeptDocumentRef: { current: null } } as never, currentOwner: () => true });
  return { scope, catalog, written, notices };
}

function documentOf(mutation: unknown): Record<string, unknown> {
  const found = (value: unknown): Record<string, unknown> | undefined => {
    if (typeof value !== "object" || value === null) return undefined;
    const record = value as Record<string, unknown>;
    if (typeof record.documentId === "string" && typeof record.name === "string") return record;
    return Object.values(record).map(found).find((entry) => entry !== undefined);
  };
  return found(mutation)!;
}

describe("the shell's document actions", () => {
  it("keeps the start document although the autosave holds it", async () => {
    const { scope, catalog, written, notices } = shell();
    expect(await scope.saveDocument()).toBe(start.documentId);
    expect(notices).toEqual(["shell.documentTransfer.document-saved"]);
    expect(written).toEqual([new TextDecoder().decode(encodeDocumentArchiveBytes(archive))]);
    expect(catalog.current.documents.map((entry) => entry.name)).toEqual([""]);
    expect(currentDocumentNameV1(catalog.current.documents, start.documentId, "Unbenannt", true)).toBe("Unbenannt");
  });

  it("renames a kept document", async () => {
    const { scope, catalog } = shell();
    await scope.saveDocument();
    await scope.renameDocument(start.documentId, "  Hall ");
    expect(catalog.current.documents.map((entry) => entry.name)).toEqual(["Hall"]);
  });
});

describe("the name of the open document", () => {
  for (const row of fixture.names) {
    it(row.name, () => expect(currentDocumentNameV1(row.kept.map(([documentId, name]) => ({ documentId: documentId!, name: name! })), row.current, row.untitled, row.canKeepUnlisted)).toBe(row.shown));
  }
});

describe("the shell's mounts", () => {
  const source = (...path: string[]) => readFileSync(join(import.meta.dirname, "../../..", ...path), "utf8");

  it("shows the list, the name button and the page title of the open document", () => {
    const host = source("🟦️.tsx");
    expect(host).toMatch(/<LocalDocumentsDialogV1 [^\n]*request=\{documentsView\}/u);
    expect(host).toMatch(/const renameShownDocument = [^\n]*renameCurrentDocument\(\)/u);
    expect(host).toMatch(/<CurrentDocumentNameV1 [^\n]*onRename=\{renameShownDocument\}/u);
    expect(host).toMatch(/<ShellMenuBar [^\n]*onSelect: renameShownDocument \}/u);
    expect(host).toContain("const documentName = browserDocumentName ?? currentDocument.name;");
    expect(host).toContain("useDocumentTitleV1(ownsPage, brand?.windowTitle ?? activeAppTitle, documentName)");
    expect(source("🎮️focus-and-input", "🟦️.tsx")).toMatch(/return \{\s*panel, activeAppTitle,/u);
  });

  it("hands the picker the one name the shell shows, whichever way it was renamed", () => {
    const host = source("🟦️.tsx");
    expect(host).toContain("<ShownDocumentContextV1.Provider value={{ name: documentName,");
    expect(source("🔎️command-bar", "🔶️scope", "🟦️.tsx")).toContain("<ShownDocumentPickerV1");
  });

  it("leaves the page title to the one that names the document", () => {
    expect(source("🎮️focus-and-input", "⌨️registers-and-context-menu", "🟦️.tsx")).not.toContain("document.title");
  });
});
