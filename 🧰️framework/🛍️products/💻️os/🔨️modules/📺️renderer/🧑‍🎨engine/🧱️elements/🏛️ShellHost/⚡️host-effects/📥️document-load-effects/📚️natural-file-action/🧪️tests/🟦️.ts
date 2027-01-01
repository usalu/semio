/** 🧪️ The TypeScript sender against the plan fixture the Rust twin reads. */
import { expect, test } from "bun:test";
import { naturalFilePickerAcceptV1, sendNaturalFilesToActionV1, type NaturalFileEntryV1 } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import { decodePackValue, encodePackValue } from "@semio-tech/framework/packs";

test("only advertises declared model MIME types compatible with the picker filter", () => {
  const declaration = { accept: [".obj"], mediaType: "model/obj", maximumBytes: 64 };
  expect(naturalFilePickerAcceptV1(declaration, ".obj")).toBe(".obj,model/obj");
  expect(naturalFilePickerAcceptV1(declaration, ".obj,model/obj")).toBe(".obj,model/obj");
  expect(naturalFilePickerAcceptV1(declaration, ".stl")).toBe(".obj");
  expect(naturalFilePickerAcceptV1({ ...declaration, mediaType: "model/stl" }, ".obj")).toBe(".obj");
});

for (const row of fixture.pickerFilters) test(`limits ${row.requested} to ${row.declared}`, () => {
  const declaration = { accept: row.declared.split(","), mediaType: row.mediaType, maximumBytes: 64 };
  expect(naturalFilePickerAcceptV1(declaration, row.requested)).toBe(row.expected);
});

for (const entry of fixture.cases)
  test(entry.name, async () => {
    const sent: { extension: string; extent: number; listed: number[] | null }[] = [];
    const tooLarge: string[] = [];
    const unfit: string[] = [];
    let listed: number[] | null = null;
    await sendNaturalFilesToActionV1({
      spec: { accept: ("accept" in entry && typeof entry.accept === "string" ? entry.accept : fixture.spec.accept).split(","), mediaType: fixture.spec.mediaType, maximumBytes: fixture.spec.maximumBytes, ...(entry.maximumCount === null ? {} : { maximumCount: entry.maximumCount }) },
      actionId: "importImage",
      args: encodePackValue(fixture.arguments),
      batchArgs: (files: readonly NaturalFileEntryV1[]) => {
        listed = files.map((file) => file.byteLength);
        return encodePackValue({ ...fixture.arguments, files });
      },
      instanceId: 1,
      send: async (_instance, declaration, action, file) => {
        const args = decodePackValue(action.args) as typeof fixture.arguments & { files?: NaturalFileEntryV1[] };
        expect(Number(args.expectedRevision)).toBe(fixture.arguments.expectedRevision);
        expect(args.lengthUnit).toBe(fixture.arguments.lengthUnit);
        expect(args.upAxis).toBe(fixture.arguments.upAxis);
        expect(args.files?.map(entry => Number(entry.byteLength)) ?? null).toEqual(listed);
        sent.push({ extension: declaration.extension, extent: file.size, listed });
      },
      files: entry.files.map((file) => Object.assign(new Blob(["x".repeat(file.size)], { type: file.mediaType }), { name: file.name })),
      track: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }),
      notify: (notice, name) => void (notice === "import-size-limit" ? tooLarge : unfit).push(name),
      word: () => {
        throw new Error("no notice expected");
      },
      show: () => {},
      current: () => true,
    });
    expect(sent).toEqual(entry.operations.map((operation) => ({ extension: operation.extension, extent: operation.extent, listed: operation.listed })));
    expect(tooLarge).toEqual(entry.tooLarge);
    expect(unfit).toEqual(entry.unfit);
  });

test("an action that declares fileName is told the name of each file", async () => {
  const sent: Uint8Array[] = [];
  const task = { signal: new AbortController().signal, progress: () => {}, finish: () => {} };
  await sendNaturalFilesToActionV1({
    spec: { accept: [".png"], mediaType: "application/octet-stream", maximumBytes: 10, named: true }, actionId: "import", args: new Uint8Array(), namedArgs: (name) => new TextEncoder().encode(name), instanceId: 1,
    send: async (_instance, _format, action) => void sent.push(action.args), files: [new File(["a"], "beach.png"), new File(["b"], "hill.png")],
    track: () => task, notify: () => {}, word: () => ({ text: "", kind: "info", code: "" }), show: () => {}, current: () => true,
  });
  expect(sent.map((args) => new TextDecoder().decode(args))).toEqual(["beach.png", "hill.png"]);
});
