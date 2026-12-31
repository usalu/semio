// @vitest-environment node
import { createRequire } from "node:module";
import { describe, expect, it, vi } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import declaration from "../../../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🛬️file-drop-port.json";
import { preselectedFilesV1, takePastedMediaV1 } from "../../🖼️media-clipboard/🟦️.ts";
import { readSelectedFilesBoundedV1 } from "../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { installNaturalFileDropV1 } from "../../../🏛️ShellHost/🛬️natural-file-drop/🟦️.ts";
import companionCases from "./🧫️fixtures/🧊️model-companions.json";
import sets from "./🧫️fixtures/🔣️.json";
import objDropCases from "./🧫️fixtures/obj-drop.cases.json";
import { acceptsDroppedSetMemberV1, DROPPED_FILE_ARG, droppedDocumentSetLimitV1, droppedSetMaximumV1, FILE_DROP_SET_ARG, FILE_DROP_SET_DOCUMENTS_ARG, droppedFileImportEffectV1, droppedSetNoticeTextV1, fileDropPortV1, importDroppedFilesV1, takeDroppedPickV1, takesDroppedSetV1, withDroppedPickV1 } from "../🟦️.ts";

const { lookup } = createRequire(import.meta.url)("mime-types") as { lookup: (name: string) => string | false };
const command = { id: "importModel", args: [{ id: declaration.typesArg, schema: { kind: "string", options: declaration.accept.map((value) => ({ value })) } }, { id: declaration.bytesArg, schema: { kind: "number", max: declaration.maximumBytes } }] };
const app = { controllerId: "studio", commands: [{ id: "paste" }], modes: [{ commands: [command] }] } as unknown as AppDefinition;
const port = { action: "importModel", accept: declaration.accept, maximumBytes: declaration.maximumBytes };

describe("the file drop port", () => {
  it("shares the selected mode's document-set limit with the chooser", () => {
    const file = { name: "chair.glb", type: "" };
    const types = { id: FILE_DROP_SET_DOCUMENTS_ARG, schema: { options: [{ value: ".glb" }] } };
    const bound = (max: number, documents: readonly unknown[]) => ({ ...command, args: [
      ...command.args, { id: FILE_DROP_SET_ARG, schema: { max } }, ...documents,
    ] });
    const withCommand = (selected: ReturnType<typeof bound>) => ({
      ...app, modes: [{ commands: [selected] }],
    }) as unknown as AppDefinition;
    const valid = withCommand(bound(4096, [types]));
    expect(droppedDocumentSetLimitV1(valid, command.id)).toBe(4096);
    expect(fileDropPortV1(valid, file)?.maximumSetBytes).toBe(4096);
    expect(droppedDocumentSetLimitV1(valid, "paste")).toBeUndefined();
    expect(droppedDocumentSetLimitV1(withCommand(bound(4096, [])), command.id)).toBeUndefined();
    expect(droppedDocumentSetLimitV1(withCommand(bound(4096, [{ ...types, schema: { options: [] } }])), command.id)).toBeUndefined();
    expect(droppedDocumentSetLimitV1(withCommand(bound(4096.5, [types])), command.id)).toBeUndefined();
  });

  it("takes the files the shared fixture names", () => {
    for (const row of declaration.files) expect(fileDropPortV1(app, { name: row.name, type: row.mime }), row.name).toEqual(row.taken ? port : undefined);
    expect(fileDropPortV1({ ...app, modes: [] } as AppDefinition, { name: "chair.glb", type: "" })).toBeUndefined();
  });

  it("declares extensions and media types that mime-types maps to each other", () => {
    const types = declaration.accept.filter((entry) => !entry.startsWith("."));
    for (const extension of declaration.accept.filter((entry) => entry.startsWith("."))) expect(types).toContain(lookup(extension));
    for (const row of declaration.files.filter((entry) => entry.name.includes("."))) expect(types.includes(lookup(row.name) || ""), row.name).toBe(row.taken);
  });

  it("imports what the app takes in drop order and opens the rest", async () => {
    const files = ["a.glb", "notes.txt", "b.glb"].map((name) => new File(["x"], name));
    const log: string[] = [];
    const dispatch = vi.fn(async ({ args }: { args: Record<string, unknown> }) => void log.push(`import ${takePastedMediaV1(args[DROPPED_FILE_ARG])![0]!.name}`));
    await importDroppedFilesV1(app, "scene", files, { open: async (file) => void log.push(`open ${file.name}`), dispatch, refuse: () => {}, report: () => {} });
    expect(log).toEqual(["import a.glb", "open notes.txt", "import b.glb"]);
    expect(dispatch).toHaveBeenCalledWith({ controllerId: "studio", action: "importModel", args: { windowId: "scene", droppedFile: expect.any(Number) } });
    expect(importDroppedFilesV1(app, "scene", [files[1]!], { open: async () => {}, dispatch, refuse: () => {}, report: () => {} })).toBeUndefined();
  });

  it("builds the effect of the picker around the dropped file", () => {
    const file = new File(["x"], "chair.glb");
    const effect = droppedFileImportEffectV1(port, [file]);
    expect(effect).toEqual({ requestFileOpen: { req: 0, accept: ".glb,model/gltf-binary", readAs: "dataUrl", importAction: "importModel", multiple: false, maxFileBytes: declaration.maximumBytes } });
    expect(preselectedFilesV1(effect as object)).toEqual([file]);
  });

  it("reads the file as text for a command that declares it", async () => {
    const textApp = { ...app, modes: [{ commands: [{ ...command, args: [...command.args, { id: declaration.textArg, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
    const file = new File(["grid"], "chair.glb");
    const textPort = fileDropPortV1(textApp, file)!;
    expect(textPort).toEqual({ ...port, readAs: "text" });
    expect(droppedFileImportEffectV1(textPort, [file])).toMatchObject({ requestFileOpen: { readAs: "text" } });
    expect(await readSelectedFilesBoundedV1([file], "text", port.maximumBytes, { signal: new AbortController().signal, progress: () => {} })).toEqual([{ name: "chair.glb", contents: "grid" }]);
  });

  it("marks a command that takes a dropped file through its chooser and lends only to that action", async () => {
    const picking = { ...app, modes: [{ commands: [{ ...command, args: [...command.args, { id: declaration.pickArg, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
    expect(fileDropPortV1(picking, { name: "chair.glb", type: "" })).toEqual({ ...port, picked: true });
    const first = new File(["1"], "a.glb");
    const owner = { pluginId: "studio", instanceId: 7, inputSeq: 20 };
    await withDroppedPickV1(owner, first, async () => {
      expect(takeDroppedPickV1({ ...owner, instanceId: 8 })).toBeUndefined();
      expect(takeDroppedPickV1({ ...owner, inputSeq: 21 })).toBeUndefined();
      expect(takeDroppedPickV1(owner)).toBe(first);
      expect(takeDroppedPickV1(owner)).toBeNull();
    });
    expect(takeDroppedPickV1(owner)).toBeUndefined();
  });

  it("refuses a file above the limit before reading it, and reads nothing once cancelled", async () => {
    const file = new File(["12345"], "chair.glb");
    const slice = vi.spyOn(file, "slice");
    const stream = vi.spyOn(file, "arrayBuffer");
    await expect(readSelectedFilesBoundedV1([file], "text", 4, { signal: new AbortController().signal, progress: () => {} })).rejects.toMatchObject({ fileName: "chair.glb", maximumBytes: 4 });
    await expect(readSelectedFilesBoundedV1([file], "text", 8, { signal: AbortSignal.abort(), progress: () => {} })).rejects.toThrow();
    expect(slice).not.toHaveBeenCalled();
    expect(stream).not.toHaveBeenCalled();
  });
});

describe("a port that takes a set", () => {
  const args = [...command.args, { id: declaration.setArg, schema: { kind: "number", max: sets.maximumSetBytes } }, { id: declaration.setDocumentsArg, schema: { kind: "string", options: sets.documents.map((value) => ({ value })) } }].map((arg) => (arg.id === declaration.typesArg ? { id: arg.id, schema: { kind: "string", options: sets.accept.map((value) => ({ value })) } } : arg));
  const setApp = { ...app, modes: [{ commands: [{ ...command, args }] }] } as unknown as AppDefinition;
  const sized = (row: { name: string; bytes: number }) => new File([new Uint8Array(row.bytes)], row.name);

  it.each(sets.drops)("$name", async (row) => {
    const log: unknown[] = [];
    await importDroppedFilesV1(setApp, "scene", row.files.map(sized), {
      open: async (file) => void log.push({ open: file.name }),
      dispatch: async ({ args: sent }) => void log.push({ import: takePastedMediaV1(sent[DROPPED_FILE_ARG])!.map((file) => file.name) }),
      refuse: (_names, maximumBytes) => void log.push({ refuse: maximumBytes }),
      report: (report) => void log.push({ report }),
    });
    expect(log).toEqual(row.log);
  });

  it("is declared by its argument and builds a picker-shaped effect of several files", () => {
    expect([declaration.setArg, declaration.setDocumentsArg]).toEqual([FILE_DROP_SET_ARG, FILE_DROP_SET_DOCUMENTS_ARG]);
    const files = [new File(["x"], "model.gltf"), new File(["x"], "model.bin")];
    const setPort = fileDropPortV1(setApp, files[0]!)!;
    expect(setPort.maximumSetBytes).toBe(sets.maximumSetBytes);
    expect(droppedFileImportEffectV1(setPort, files)).toMatchObject({ requestFileOpen: { multiple: true, importAction: command.id } });
    expect(preselectedFilesV1(droppedFileImportEffectV1(setPort, files) as object)).toEqual(files);
  });

  it("chooses the notice text by what was left out, in English and German", () => {
    for (const row of sets.notices) {
      expect(droppedSetNoticeTextV1(row.report, "en-GB")).toBe(row.en ?? undefined);
      expect(droppedSetNoticeTextV1(row.report, "de-CH")).toBe(row.de ?? undefined);
    }
  });

  it("takes no set for a command that declares the chooser's route too: each file is handed and held by itself", async () => {
    const picking = { ...app, modes: [{ commands: [{ ...command, args: [...args, { id: declaration.pickArg, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
    expect(fileDropPortV1(picking, { name: "a.glb", type: "" })).toMatchObject({ picked: true });
    expect(fileDropPortV1(picking, { name: "a.glb", type: "" })!.maximumSetBytes).toBeUndefined();
    expect([takesDroppedSetV1(setApp), takesDroppedSetV1(picking)]).toEqual([true, false]);
    const handed: (readonly string[])[] = [];
    await importDroppedFilesV1(picking, "scene", [new File(["1"], "a.glb"), new File(["2"], "b.glb")], { open: async () => {}, dispatch: async ({ args: sent }) => void handed.push(takePastedMediaV1(sent[DROPPED_FILE_ARG])!.map((file) => file.name)), refuse: () => {}, report: () => {} });
    expect(handed).toEqual([["a.glb"], ["b.glb"]]);
  });

  it("gives every language to a locale without texts", () => {
    const row = sets.notices.at(-1)!;
    const [en, de] = [row.en!.split("\n"), row.de!.split("\n")];
    expect(droppedSetNoticeTextV1(row.report, "fr")).toBe(en.map((line, index) => `${line} | ${de[index]}`).join("\n"));
  });

  it.each(sets.folders)("reads a dropped folder: $name", async (row) => {
    type Node = { name: string; children?: Node[] };
    const entry = (node: Node): unknown => {
      if (node.children === undefined) return { name: node.name, isFile: true, isDirectory: false, file: (done: (file: File) => void) => done(new File(["x"], node.name)) };
      return { name: node.name, isFile: false, isDirectory: true, createReader: () => { const batches = [node.children!.map(entry), []]; return { readEntries: (done: (batch: unknown[]) => void) => done(batches.shift()!) }; } };
    };
    const listeners = new Map<string, (event: Event) => void>();
    let read: Promise<readonly File[]> | undefined;
    installNaturalFileDropV1({ addEventListener: (type, listener) => void listeners.set(type, listener), removeEventListener: () => {} }, async () => {}, (_files, _target, _client, tree) => { read = tree?.(); return Promise.resolve(); });
    listeners.get("drop")!({ defaultPrevented: false, preventDefault: () => {}, target: null, dataTransfer: { types: ["Files"], files: [], items: (row.entries as Node[]).map((node) => ({ webkitGetAsEntry: () => entry(node) })) } } as unknown as Event);
    expect((await read)?.map((file) => file.name)).toEqual(row.files ?? undefined);
  });
});

describe("the glTF companion drop", () => {
  const args = [...command.args.map(arg => arg.id === declaration.typesArg ? { ...arg, schema: { options: [".gltf", ".glb"].map(value => ({ value })) } } : arg), { id: "fileModelSetAsGlb", presentation: { kind: "hidden" }, schema: { kind: "boolean" } }];
  const modelApp = { ...app, modes: [{ commands: [{ ...command, args }] }] } as unknown as AppDefinition;

  it.each(companionCases.cases)("$name", async (row) => {
    const log: unknown[] = [];
    await importDroppedFilesV1(modelApp, "scene", row.files.map(name => new File(["x"], name)), {
      open: async file => void log.push({ open: file.name }),
      dispatch: async ({ args }) => void log.push({ import: takePastedMediaV1(args[DROPPED_FILE_ARG])?.map(file => file.name) }),
      refuse: () => { throw new Error("unexpected file refusal"); },
      report: report => void log.push({ report }),
    });
    expect(log).toEqual(row.log);
  });

  it("admits only unclaimed glTF companions and refuses oversize sets before dispatch", async () => {
    const primary = new File(["{}"], "model.gltf");
    const texture = new File([new Uint8Array(Math.min(declaration.maximumBytes, 8 * 1024 * 1024))], "texture.png");
    const model = fileDropPortV1(modelApp, primary)!;
    const pictureApp = { ...modelApp, commands: [{ id: "importPhoto", args: [{ id: declaration.typesArg, schema: { options: [{ value: ".png" }] } }, { id: declaration.bytesArg, schema: { max: 1024 } }] }] } as unknown as AppDefinition;
    expect(acceptsDroppedSetMemberV1(modelApp, model, primary, texture)).toBe(true);
    expect(acceptsDroppedSetMemberV1(pictureApp, model, primary, texture)).toBe(false);
    expect(acceptsDroppedSetMemberV1(modelApp, model, primary, new File(["x"], "notes.txt"))).toBe(false);
    expect(droppedSetMaximumV1(modelApp, model, [primary, texture])).toBe(Math.min(declaration.maximumBytes, 8 * 1024 * 1024));
    const dispatch = vi.fn(async () => {});
    const refuse = vi.fn();
    const read = vi.spyOn(texture, "slice");
    await importDroppedFilesV1(modelApp, "scene", [primary, texture], { open: async () => {}, dispatch, refuse, report: () => {} });
    expect(refuse).toHaveBeenCalledWith(primary.name, Math.min(declaration.maximumBytes, 8 * 1024 * 1024));
    expect(dispatch).not.toHaveBeenCalled();
    expect(read).not.toHaveBeenCalled();
  });

  it("expands folder drops only for eligible model ports", () => {
    expect(takesDroppedSetV1(modelApp)).toBe(true);
    for (const id of [declaration.pickArg, declaration.textArg]) {
      const single = { ...app, modes: [{ commands: [{ ...command, args: [...args, { id, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
      expect(takesDroppedSetV1(single)).toBe(false);
    }
  });
});


describe("the OBJ companion drop", () => {
  const args = [...command.args.map(arg => arg.id === declaration.typesArg ? { ...arg, schema: { options: [".obj"].map(value => ({ value })) } } : arg), { id: "fileObjSetAsGlb", presentation: { kind: "hidden" }, schema: { kind: "boolean" } }];
  const objApp = { ...app, modes: [{ commands: [{ ...command, args }] }] } as unknown as AppDefinition;
  it.each(objDropCases.cases)("$name", async row => {
    const log: unknown[] = [];
    await importDroppedFilesV1(objApp, "scene", row.files.map(name => new File(["x"], name)), { open: async file => void log.push({ open: file.name }), dispatch: async ({ args }) => void log.push({ import: takePastedMediaV1(args[DROPPED_FILE_ARG])?.map(file => file.name) }), refuse: () => { throw new Error("unexpected refusal"); }, report: report => void log.push({ report }) });
    expect(log).toEqual(row.log);
  });
  it("keeps companion ownership and enforces the set cap", async () => {
    const primary = new File(["x"], "mesh.obj"), material = new File([new Uint8Array(8 * 1024 * 1024)], "surface.mtl");
    const port = fileDropPortV1(objApp, primary)!;
    expect(takesDroppedSetV1(objApp)).toBe(true);
    expect(acceptsDroppedSetMemberV1(objApp, port, primary, material)).toBe(true);
    const other = { ...objApp, commands: [{ id: "materials", args: [{ id: declaration.typesArg, schema: { options: [{ value: ".mtl" }] } }, { id: declaration.bytesArg, schema: { max: 1024 } }] }] } as unknown as AppDefinition;
    expect(acceptsDroppedSetMemberV1(other, port, primary, material)).toBe(false);
    const dispatch = vi.fn(), refuse = vi.fn();
    await importDroppedFilesV1(objApp, "scene", [primary, material], { open: async () => {}, dispatch, refuse, report: () => {} });
    expect(dispatch).not.toHaveBeenCalled();
    expect(refuse).toHaveBeenCalledWith(primary.name, Math.min(port.maximumBytes, 8 * 1024 * 1024));
  });
});
