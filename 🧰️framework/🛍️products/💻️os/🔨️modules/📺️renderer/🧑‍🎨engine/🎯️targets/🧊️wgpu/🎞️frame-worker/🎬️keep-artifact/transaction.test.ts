import { afterEach, expect, test, vi } from "vitest";
import destination from "./🔣️destination-schema.json" with { type: "json" };

const state = vi.hoisted(() => ({ references: [] as string[], receipt: true, sourceRevision: "2", destinationRevision: "1", published: true, destroyed: 0, selection: null as unknown }));
vi.mock("../../../../🎬️media/📤️file/🟦️.ts", () => ({
  declaredMediaFileExportV1: () => ({ outputPort: "playback:out", filename: "render.wav", mediaType: "audio/wav", formatKind: "wav", portMediaType: { class: "audio", form: "wave" } }),
  downloadDeclaredMediaFileV1: async (operation: any) => { state.selection = operation.selection; const sink = await operation.sinkFactory("render.wav", "audio/wav"); await sink.write(Uint8Array.of(1, 2)); await sink.close(); return true; },
}));
vi.mock("../../../../🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts", () => ({ naturalFileMediaInputV1: () => ({ port: "natural", descriptor: {}, maximumBytes: 16 }) }));
vi.mock("../../../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/📄️natural-file-format.ts", () => ({ matchesGeneratedMediaImportV1: (app: any) => app.id === "editor" }));
vi.mock("../../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts", async importOriginal => ({ ...await importOriginal<typeof import("../../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts")>(), localArtifactAdmissionV1: async (input: { documentId: string }) => ({ document: { documentId: input.documentId }, binding: { path: "/@browser/out" }, archive: Uint8Array.of(3) }) }));
vi.mock("../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts", () => ({ sharedBrowserFolderV1: () => ({ admitFresh: async (_path: string, _id: string, _archive: Uint8Array, _signal: AbortSignal, verify: () => Promise<void>) => { await verify(); return state.receipt ? { head: { generation: "g" } } : null; } }) }));
vi.mock("@semio-tech/framework/wire-contracts", () => ({ decodeDocumentArchiveBytes: () => ({}) }));
import { createWgpuPlaybackKeepV1 } from "./🟦️.ts";

afterEach(() => { vi.unstubAllGlobals(); state.references = []; state.receipt = true; state.sourceRevision = "2"; state.destinationRevision = "1"; state.published = true; state.destroyed = 0; state.selection = null; });

function setup(onImport: () => void = () => {}, artifactSchema: unknown = "audio") {
  vi.stubGlobal("indexedDB", {}); vi.stubGlobal("navigator", { locks: {} });
  const producer = { pluginId: "source", manifest: { apps: [{ id: "source-app", controllerId: "controller" }] }, readAppDocumentIdentity: async () => ({ appInstanceId: 7, parentDocumentId: "source-document", baseRevision: state.sourceRevision }) };
  const editor = { pluginId: "editor-plugin", manifest: { apps: [{ id: "editor", io: { artifactSchema } }] }, createApp: async () => 8, destroyApp: async () => { state.destroyed++; }, importAppMedia: async () => { onImport(); }, readAppDocumentIdentity: async () => ({ appInstanceId: 8, parentDocumentId: "new-document", baseRevision: state.destinationRevision }), readAppDocumentArchive: async () => Uint8Array.of(3), inspectPortableArchive: async () => state.references };
  const requests: any[] = [];
  const plugins = new Map<string, any>([["source", producer], ["editor-plugin", editor]]);
  const keep = createWgpuPlaybackKeepV1(plugins as never, async request => { const body = JSON.parse(request); requests.push(body); return JSON.stringify(body.op === "local-catalog-generated-folder" ? "/@browser" : state.published); });
  const slot = { pluginId: "source", controllerId: "controller", appInstanceId: 7, windowId: "window", props: { mediaType: "audio/wav", resource: { kind: "artifact-media-export", appInstanceId: 7, controllerId: "controller", outputPort: "playback:out", parentDocumentId: "source-document", revision: "2", generation: "3", variant: 1 } } } as never;
  return { keep, slot, requests, plugins, editor };
}

test("keeps the selected output and reports each stage", async () => {
  const { keep, slot, requests } = setup(), signal = new AbortController().signal, stages: string[] = [];
  expect(await keep.refresh(signal)).toBe(true);
  expect(keep.available(slot)).toBe(true);
  await keep.keep(slot, signal, () => true, stage => { stages.push(stage); });
  expect(state.selection).toMatchObject({ windowId: "window", generation: "3", variant: 1 });
  expect(requests[1]).toEqual({ op: "local-catalog-publish-generated", documentId: "new-document", generation: "g" });
  expect(stages).toContain("export"); expect(stages).toContain("import"); expect(stages).toContain("archive"); expect(stages).toContain("catalog");
  expect(state.destroyed).toBe(1);
});

test("refuses references and leaves a pending publication visible on missing acknowledgment", async () => {
  const { keep, slot, requests } = setup(), signal = new AbortController().signal;
  await keep.refresh(signal);
  state.references = ["referenced"];
  await expect(keep.keep(slot, signal, () => true)).rejects.toThrow("external-references");
  expect(requests).toHaveLength(1);
  state.references = []; state.published = false;
  await expect(keep.keep(slot, signal, () => true)).rejects.toThrow("keep-publication-pending");
  expect(state.destroyed).toBe(2);
});


test("cancellation during import retires the actor before any catalog publication", async () => {
  const controller = new AbortController(), { keep, slot, requests } = setup(() => controller.abort());
  await keep.refresh(controller.signal);
  await expect(keep.keep(slot, controller.signal, () => true)).rejects.toThrow();
  expect(requests).toHaveLength(1);
  expect(state.destroyed).toBe(1);
});

test.each(destination.invalid)("refuses malformed destination schema %j before exporting", async artifactSchema => {
  const { keep, slot, requests } = setup(undefined, artifactSchema);
  const signal = new AbortController().signal;
  await keep.refresh(signal);
  expect(keep.available(slot)).toBe(false);
  await expect(keep.keep(slot, signal, () => true)).rejects.toThrow("keep-unavailable");
  expect(state.selection).toBeNull();
  expect(requests).toHaveLength(1);
});


test("activates one admitted deferred editor and revalidates it before exporting", async () => {
  const { keep, slot, plugins, editor } = setup(), signal = new AbortController().signal;
  plugins.delete("editor-plugin");
  const activate = vi.fn(async () => { plugins.set("editor-plugin", editor); });
  keep.setEditorCatalog(new Map([["editor-plugin", editor.manifest]]) as never, { available: () => true, activate });
  await keep.refresh(signal);
  expect(keep.available(slot)).toBe(true);
  await keep.keep(slot, signal, () => true);
  expect(activate).toHaveBeenCalledWith("editor-plugin", signal);
  expect(state.destroyed).toBe(1);
});

test("refuses ambiguous or changed deferred editor declarations before export", async () => {
  const { keep, slot, plugins, editor } = setup(), signal = new AbortController().signal;
  plugins.delete("editor-plugin");
  const activate = vi.fn(async () => { plugins.set("editor-plugin", { ...editor, manifest: { apps: [{ id: "different", io: { artifactSchema: "audio" } }] } }); });
  keep.setEditorCatalog(new Map([["editor-plugin", editor.manifest], ["other-plugin", editor.manifest]]) as never, { available: () => true, activate });
  await keep.refresh(signal);
  expect(keep.available(slot)).toBe(false);
  keep.setEditorCatalog(new Map([["editor-plugin", editor.manifest]]) as never, { available: () => true, activate });
  await expect(keep.keep(slot, signal, () => true)).rejects.toThrow("keep-editor-changed");
  expect(state.selection).toBeNull();
});

test("cancellation while activating an editor never exports", async () => {
  const controller = new AbortController(), { keep, slot, plugins, editor } = setup();
  plugins.delete("editor-plugin");
  keep.setEditorCatalog(new Map([["editor-plugin", editor.manifest]]) as never, { available: () => true, activate: async () => { controller.abort(); } });
  await keep.refresh(controller.signal);
  await expect(keep.keep(slot, controller.signal, () => true)).rejects.toThrow();
  expect(state.selection).toBeNull();
});
