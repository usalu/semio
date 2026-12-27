/** 🛬️ The raster image drop against the shell's own file drop port: what it takes, what it hands the import command and what stays with Open File; sharp confirms each media type names real image bytes. The media clipboard module is stood in for: its route module is not on this machine. */
import { describe, expect, it, mock } from "bun:test";
import sharp from "sharp";
import type { AppDefinition } from "@semio-tech/framework";
import law from "./drop.json";
import picker from "./fixture.json";

const helpers = "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/";
const offered = new Map<unknown, readonly File[]>();
const effects: unknown[] = [];
mock.module(`${helpers}🖼️media-clipboard/🟦️.ts`, () => ({
  offerPastedMediaV1: (files: readonly File[]) => (offered.set(offered.size + 1, files), offered.size),
  pastedMediaImportEffectV1: (...call: unknown[]) => (effects.push(call), { requestFileOpen: {} }),
}));
const { DROPPED_FILE_ARG, droppedFileImportEffectV1, fileDropPortV1, importDroppedFilesV1 } = await import(`${helpers}🛬️file-drop-port/🟦️.ts`);

const args = [
  { id: "fileDrop", schema: { options: law.accept.map((value) => ({ value })) } },
  { id: "fileDropBytes", schema: { max: law.maximumBytes } },
];
const app = { controllerId: "raster", commands: [{ id: "paste" }, { id: law.action, args }] } as unknown as AppDefinition;
const port = { action: law.action, accept: law.accept, maximumBytes: law.maximumBytes };

describe("the raster image drop", () => {
  it("takes exactly what the picker takes, within the same limit", () => {
    expect(law.accept).toEqual(picker.picker.accept.split(","));
    expect([law.action, law.maximumBytes]).toEqual([picker.picker.importAction, picker.picker.maxFileBytes]);
    for (const file of law.files) expect(fileDropPortV1(app, { name: file.name, type: file.mime }), file.name).toEqual(file.taken ? port : undefined);
  });

  it("names media types sharp produces for real images", async () => {
    for (const format of ["png", "jpeg", "gif", "tiff", "webp"] as const) {
      const bytes = await sharp({ create: { width: 2, height: 2, channels: 4, background: "#f00" } }).toFormat(format).toBuffer();
      expect((await sharp(bytes).metadata()).format).toBe(format);
      expect(fileDropPortV1(app, { name: "unnamed", type: `image/${format}` })?.action).toBe(law.action);
    }
  });

  it("dispatches the import for each image in drop order and opens the rest", async () => {
    const files = ["a.png", "work.semio", "b.webp"].map((name) => new File(["x"], name));
    const log: string[] = [];
    await importDroppedFilesV1(app, "composite", files, {
      open: async (file: File) => void log.push(`open ${file.name}`),
      dispatch: async (action: { args: Record<string, unknown> }) => {
        expect(action).toEqual({ controllerId: "raster", action: law.action, args: { windowId: "composite", [DROPPED_FILE_ARG]: expect.any(Number) } });
        log.push(`import ${offered.get(action.args[DROPPED_FILE_ARG])![0]!.name}`);
      },
      refuse: () => {},
      report: () => {},
    });
    expect(log).toEqual(["import a.png", "open work.semio", "import b.webp"]);
  });

  it("turns the dropped argument into the picker's file-open effect with the port's types and limit", () => {
    const file = new File(["x"], "a.png", { type: "image/png" });
    droppedFileImportEffectV1(port, [file]);
    expect(effects).toEqual([[{ action: law.action, mimeTypes: law.accept, maximumBytes: law.maximumBytes }, [file]]]);
  });
});
