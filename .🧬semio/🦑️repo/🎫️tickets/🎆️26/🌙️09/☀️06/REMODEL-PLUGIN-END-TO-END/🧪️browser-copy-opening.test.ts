import { expect, test } from "bun:test";
import fixture from "./🧫️browser-copy.json" with { type: "json" };
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1, documentFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { openBrowserDocumentCopyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";

for (const scenario of ["success", "identityChange", "refused", "notShown"] as const) test(`copy opening: ${scenario}`, async () => {
  const log: string[] = [], text = new TextEncoder(), decode = new TextDecoder();
  let copied = false, saved: string | undefined, kept = false;
  const program = {
    load: async () => { throw Error("load must not replace copy"); },
    identity: async () => { const identity = copied && scenario === "identityChange" ? "donor" : "fresh"; log.push(`identity ${identity}`); return identity; },
    copy: async (bytes: Uint8Array, signal: AbortSignal) => { expect(signal.aborted).toBe(false); log.push(`copy ${decode.decode(bytes)}`); copied = true; },
    archive: async () => { log.push("archive"); return text.encode("canonical"); },
    attach: async (id: string, key: string) => { log.push(`attach ${id} ${key}`); return true; },
    publish: async (name: string) => { log.push(`publish ${name}`); return scenario !== "notShown"; },
    discard: async () => { log.push("discard"); },
  };
  const port = { start: async (schema: string) => { log.push(`start ${schema}`); return program; } };
  const library = { open: async (_file: Uint8Array, options?: { signal?: AbortSignal; transform?: (archive: Uint8Array, schema: string) => Promise<Uint8Array> }) => { const archive = await options!.transform!(text.encode("donor"), "drawing"); saved = decode.decode(archive); log.push(`save ${saved}`); return "entry"; }, list: async () => { log.push("list"); return [{ id: "entry", name: "Drawing" }] as never; } };
  const run = openBrowserDocumentCopyV1(port, library, text.encode("file"), new AbortController().signal, id => { kept = true; log.push(`kept ${id}`); }, async id => { log.push(`authorize ${id}`); return scenario !== "refused"; });
  if (scenario === "success") expect(await run).toBe("entry"); else await expect(run).rejects.toThrow();
  expect(log).toEqual(fixture[scenario]);
  expect(saved).toBe(scenario === "identityChange" ? undefined : "canonical");
  expect(kept).toBe(scenario !== "identityChange");
});


test("real library commits canonical copy and holds the original image parts", async () => {
  const encoder = new TextEncoder(), decoder = new TextDecoder(), store = await createBrowserStoreV1(memoryRecordStoreV1());
  const held: unknown[][] = [];
  const blobs = { get: async () => undefined, pin: async (holder: string, parts: readonly unknown[]) => { held.push([holder, parts]); }, hold: async () => [], acknowledge: async () => ({}) };
  const library = browserLibraryV1(store, blobs, () => "copy-entry"), image = { hash: "a".repeat(64), mediaType: "image/png", encoding: "identity", bytes: encoder.encode("image") };
  const file = await documentFileV1({ name: "Drawing", schema: "drawing" }, encoder.encode("donor"), [image]);
  const original = file.slice();
  const program = { load: async () => {}, copy: async (archive: Uint8Array) => { expect(decoder.decode(archive)).toBe("donor"); }, identity: async () => "fresh", archive: async () => encoder.encode("canonical"), attach: async () => true, publish: async () => true, discard: async () => {} };
  const id = await openBrowserDocumentCopyV1({ start: async () => program }, library, file, new AbortController().signal, () => {}, async () => true);
  expect(decoder.decode((await store.read(id))!.bytes)).toBe("canonical");
  expect(await store.references(id)).toEqual([image.hash]);
  expect(held).toEqual([[`browser:${id}`, [image]]]);
  expect(file).toEqual(original);
});


test("cancellation after commit keeps the copy and retires only its provisional program", async () => {
  const controller = new AbortController(), log: string[] = [], text = new TextEncoder();
  const program = { load: async () => {}, copy: async () => {}, identity: async () => "fresh", archive: async () => text.encode("canonical"), attach: async () => { log.push("attach"); return true; }, publish: async () => true, discard: async () => { log.push("discard"); } };
  const library = { open: async (_file: Uint8Array, options?: { transform?: (archive: Uint8Array, schema: string) => Promise<Uint8Array> }) => { await options!.transform!(text.encode("donor"), "drawing"); log.push("committed"); return "entry"; }, list: async () => [] as never };
  await expect(openBrowserDocumentCopyV1({ start: async () => program }, library, text.encode("file"), controller.signal, () => { log.push("kept"); controller.abort(); }, async () => { log.push("authorize"); return true; })).rejects.toThrow();
  expect(log).toEqual(["committed", "kept", "discard"]);
});
