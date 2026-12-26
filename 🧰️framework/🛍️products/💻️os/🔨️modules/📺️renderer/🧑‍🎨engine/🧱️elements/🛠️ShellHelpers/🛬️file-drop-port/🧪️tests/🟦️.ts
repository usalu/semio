// @vitest-environment node
import { createRequire } from "node:module";
import { describe, expect, it, vi } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import declaration from "../../../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🛬️file-drop-port.json";
import { preselectedFilesV1, takePastedMediaV1 } from "../../🖼️media-clipboard/🟦️.ts";
import { readSelectedFilesBoundedV1 } from "../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DROPPED_FILE_ARG, droppedFileImportEffectV1, fileDropPortV1, holdDroppedPickV1, importDroppedFilesV1, picksDroppedFileV1, takeDroppedPickV1 } from "../🟦️.ts";

const { lookup } = createRequire(import.meta.url)("mime-types") as { lookup: (name: string) => string | false };
const command = { id: "importModel", args: [{ id: declaration.typesArg, schema: { kind: "string", options: declaration.accept.map((value) => ({ value })) } }, { id: declaration.bytesArg, schema: { kind: "number", max: declaration.maximumBytes } }] };
const app = { controllerId: "studio", commands: [{ id: "paste" }], modes: [{ commands: [command] }] } as unknown as AppDefinition;
const port = { action: "importModel", accept: declaration.accept, maximumBytes: declaration.maximumBytes };

describe("the file drop port", () => {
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
    await importDroppedFilesV1(app, "scene", files, { open: async (file) => void log.push(`open ${file.name}`), dispatch });
    expect(log).toEqual(["import a.glb", "open notes.txt", "import b.glb"]);
    expect(dispatch).toHaveBeenCalledWith({ controllerId: "studio", action: "importModel", args: { windowId: "scene", droppedFile: expect.any(Number) } });
    expect(importDroppedFilesV1(app, "scene", [files[1]!], { open: async () => {}, dispatch })).toBeUndefined();
  });

  it("builds the effect of the picker around the dropped file", () => {
    const file = new File(["x"], "chair.glb");
    const effect = droppedFileImportEffectV1(port, file);
    expect(effect).toEqual({ requestFileOpen: { req: 0, accept: ".glb,model/gltf-binary", readAs: "dataUrl", importAction: "importModel", multiple: false, maxFileBytes: declaration.maximumBytes } });
    expect(preselectedFilesV1(effect as object)).toEqual([file]);
  });

  it("reads the file as text for a command that declares it", async () => {
    const textApp = { ...app, modes: [{ commands: [{ ...command, args: [...command.args, { id: declaration.textArg, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
    const file = new File(["grid"], "chair.glb");
    const textPort = fileDropPortV1(textApp, file)!;
    expect(textPort).toEqual({ ...port, readAs: "text" });
    expect(droppedFileImportEffectV1(textPort, file)).toMatchObject({ requestFileOpen: { readAs: "text" } });
    expect(await readSelectedFilesBoundedV1([file], "text", port.maximumBytes, { signal: new AbortController().signal, progress: () => {} })).toEqual([{ name: "chair.glb", contents: "grid" }]);
  });

  it("marks a command that takes the dropped file over the chooser's route, and holds the file for that chooser once", () => {
    const picking = { ...app, modes: [{ commands: [{ ...command, args: [...command.args, { id: declaration.pickArg, schema: { kind: "boolean" } }] }] }] } as unknown as AppDefinition;
    expect(fileDropPortV1(picking, { name: "chair.glb", type: "" })).toEqual({ ...port, picked: true });
    expect([picksDroppedFileV1(picking, "importModel"), picksDroppedFileV1(picking, "paste"), picksDroppedFileV1(app, "importModel")]).toEqual([true, false, false]);
    const [first, second] = [new File(["1"], "a.glb"), new File(["2"], "b.glb")];
    holdDroppedPickV1(7, first);
    holdDroppedPickV1(7, second);
    expect([takeDroppedPickV1(8), takeDroppedPickV1(7), takeDroppedPickV1(7), takeDroppedPickV1(7)]).toEqual([undefined, first, second, undefined]);
    holdDroppedPickV1(7, first);
    holdDroppedPickV1(7, undefined);
    expect(takeDroppedPickV1(7)).toBeUndefined();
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
