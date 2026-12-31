import { expect, test } from "bun:test";
import { strToU8, unzipSync, zipSync } from "three/addons/libs/fflate.module.js";
import bounded from "./bounded-read.json";
import { pickPortableCatalogV1, PortableCatalogBindingRefusal } from "./🟦️.ts";

const manifest = '{"schema":"manifest","coordinate":-0.0,"id":9007199254740993,"objectKinds":[{"representations":[{"url":"semio-catalog:meshes/0.glb"}]}]}';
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

function observedCatalog(corrupt: boolean) {
  const mesh = new Uint8Array(bounded.meshBytes);
  mesh.set(glb);
  const words = new DataView(mesh.buffer);
  words.setUint32(8, mesh.length, true);
  words.setUint32(24, mesh.length - 32, true);
  words.setUint32(28, 0x004e4942, true);
  const archive = Uint8Array.from(zipSync({ "catalog.json": strToU8(manifest), "meshes/0.glb": mesh }, { level: 0 }));
  const independent = unzipSync(archive);
  expect(independent["meshes/0.glb"]).toEqual(mesh);
  if (corrupt) {
    const marker = new TextEncoder().encode("glTF");
    const start = archive.findIndex((byte, index) => byte === marker[0] && marker.every((part, delta) => archive[index + delta] === part));
    expect(start).toBeGreaterThan(0);
    archive[start + mesh.length - bounded.corruptByteFromEndOfMesh] ^= 1;
  }
  const reads: number[] = [];
  class Source extends File {
    override arrayBuffer(): Promise<ArrayBuffer> {
      throw new Error("whole archive read");
    }
    override slice(start?: number, end?: number, type?: string): Blob {
      const part = super.slice(start, end, type);
      const slice = part.slice.bind(part);
      part.slice = (from, to, contentType) => {
        const chunk = slice(from, to, contentType), read = chunk.arrayBuffer.bind(chunk);
        chunk.arrayBuffer = () => { reads.push(chunk.size); return read(); };
        return chunk;
      };
      return part;
    }
  }
  return { file: new Source([archive], name), mesh, reads };
}

test("verifies and stages a multi-window ZIP without reading the whole archive", async () => {
  const { file, mesh, reads } = observedCatalog(false);
  const progress: number[] = [];
  const selected = await pickPortableCatalogV1(file, "manifest", {
    signal: new AbortController().signal,
    progress: (done, total) => progress.push(done / total),
    keep: async blob => {
      expect(blob.size).toBe(mesh.length);
      expect(Math.max(...reads)).toBeLessThanOrEqual(bounded.maximumReadBytes);
      expect(reads.length).toBeGreaterThan(4);
      expect(new Uint8Array(await blob.arrayBuffer())).toEqual(mesh);
      return "semio-blob:" + "a".repeat(64) + ":" + blob.size + "b";
    },
  });
  expect(selected.references).toEqual(["semio-blob:" + "a".repeat(64) + ":" + mesh.length + "b"]);
  expect(progress.some(value => value > 0 && value < 1)).toBe(true);
  expect(progress.at(-1)).toBe(1);
  expect(progress.every((value, index) => index === 0 || value >= progress[index - 1]!)).toBe(true);
});

test("rejects a corrupt late ZIP chunk before staging or invoking a guest", async () => {
  const { file, reads } = observedCatalog(true);
  await expect(pickPortableCatalogV1(file, "manifest", {
    signal: new AbortController().signal, progress() {},
    keep: async () => { throw new Error("unexpected write"); },
  })).rejects.toThrow("stored-zip.invalid");
  expect(Math.max(...reads)).toBeLessThanOrEqual(bounded.maximumReadBytes);
});

test("refuses an unbound catalog before staging", async () => {
  const contents = JSON.stringify({ schema: "manifest", objectKinds: [{ representations: [{ url: "semio-catalog:meshes/1.glb" }] }] });
  const archive = new File([Uint8Array.from(zipSync({ "catalog.json": strToU8(contents), "meshes/0.glb": glb }, { level: 0 }))], name);
  let staged = false;
  await expect(pickPortableCatalogV1(archive, "manifest", { signal: new AbortController().signal, progress() {}, keep: async () => { staged = true; return reference; } })).rejects.toBeInstanceOf(PortableCatalogBindingRefusal);
  expect(staged).toBe(false);
});
