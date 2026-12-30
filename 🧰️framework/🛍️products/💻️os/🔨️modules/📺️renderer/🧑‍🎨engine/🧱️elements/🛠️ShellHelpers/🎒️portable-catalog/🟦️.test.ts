import { expect, test } from "bun:test";
import { strToU8, zipSync } from "three/addons/libs/fflate.module.js";
import { pickPortableCatalogV1 } from "./🟦️.ts";

const manifest = '{"schema":"manifest","coordinate":-0.0,"id":9007199254740993}';
const name = "test.puzzle-catalog.zip";
const glb = new TextEncoder().encode("glTF\u0002\0\0\0\u0018\0\0\0\u0004\0\0\0JSON{}  ");
const reference = "semio-blob:" + "a".repeat(64) + ":24b";
const file = (extra: Record<string, Uint8Array> = { "meshes/0.glb": glb }) =>
  new File([Uint8Array.from(zipSync({ "catalog.json": strToU8(manifest), ...extra }, { level: 0 }))], name);

test("stages only exact ZIP members and forwards the unchanged manifest", async () => {
  const calls: number[][] = [];
  const pick = await pickPortableCatalogV1(file(), "manifest", {
    signal: new AbortController().signal,
    progress: () => {},
    keep: async blob => {
      calls.push(Array.from(new Uint8Array(await blob.arrayBuffer())));
      return reference;
    },
  });
  expect(pick).toEqual({ name, contents: manifest, args: { fileCatalog: "manifest", fileCatalogAssets: JSON.stringify({ 0: reference }) }, references: [reference] });
  expect(calls).toEqual([Array.from(glb)]);
});

test("rejects foreign catalogs and malformed members before pinning any bytes", async () => {
  const controls = {
    signal: new AbortController().signal,
    progress: () => {},
    keep: async () => { throw new Error("unexpected write"); },
  };
  await expect(pickPortableCatalogV1(file(), "block5d.catalog.geometry.v2", controls)).rejects.toThrow("portable-catalog.invalid");
  const malformed: readonly Record<string, Uint8Array>[] = [
    { "meshes/01.glb": glb }, { "meshes/0.glb": glb, "meshes/1.glb": Uint8Array.of(1) }, { "../escape": glb },
  ];
  for (const members of malformed) {
    await expect(pickPortableCatalogV1(file(members), "manifest", controls)).rejects.toThrow("portable-catalog.invalid");
  }
  const signal = AbortSignal.abort();
  await expect(pickPortableCatalogV1(file(), "manifest", { ...controls, signal })).rejects.toBe(signal.reason);
});
