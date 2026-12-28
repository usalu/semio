/** 🧪️ The TypeScript sender against the plan fixture the Rust twin reads. */
import { expect, test } from "bun:test";
import { sendNaturalFilesToActionV1, type NaturalFileEntryV1 } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

for (const entry of fixture.cases)
  test(entry.name, async () => {
    const sent: { extension: string; extent: number; listed: number[] | null }[] = [];
    const tooLarge: string[] = [];
    const unfit: string[] = [];
    let listed: number[] | null = null;
    await sendNaturalFilesToActionV1({
      spec: { accept: ("accept" in entry && typeof entry.accept === "string" ? entry.accept : fixture.spec.accept).split(","), mediaType: fixture.spec.mediaType, maximumBytes: fixture.spec.maximumBytes, ...(entry.maximumCount === null ? {} : { maximumCount: entry.maximumCount }) },
      actionId: "importImage",
      args: new Uint8Array(),
      batchArgs: (files: readonly NaturalFileEntryV1[]) => {
        listed = files.map((file) => file.byteLength);
        return new Uint8Array();
      },
      instanceId: 1,
      send: async (_instance, declaration, _action, file) => void sent.push({ extension: declaration.extension, extent: file.size, listed }),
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
