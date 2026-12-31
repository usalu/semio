import { expect, test } from "bun:test";
import { createHash, webcrypto } from "node:crypto";
import { savedFolderSourceV1 } from "./folder-source.ts";

test("saved folder source seals exact bytes and checks the owner on every page", async () => {
  const bytes = new Uint8Array([0, 1, 2, 127, 128, 255]);
  let current = true;
  const signal = new AbortController().signal;
  const source = await savedFolderSourceV1(bytes, "doc", "schema", signal, () => current, webcrypto.subtle as SubtleCrypto);
  expect(Buffer.from(source.seal.sha256).toString("hex")).toBe(createHash("sha256").update(bytes).digest("hex"));
  expect(source.seal.bytes).toBe(bytes.length);
  expect(await source.read(1, 3)).toEqual(bytes.slice(1, 4));
  current = false;
  await expect(source.read(0, 1)).rejects.toThrow();
  expect(await source.current()).toBe(false);
});

test("saved folder source rejects aborted and superseded ownership", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(savedFolderSourceV1(new Uint8Array([1]), "doc", "schema", controller.signal, () => true, webcrypto.subtle as SubtleCrypto)).rejects.toThrow();
  await expect(savedFolderSourceV1(new Uint8Array([1]), "doc", "schema", new AbortController().signal, () => false, webcrypto.subtle as SubtleCrypto)).rejects.toThrow();
});
