import catalogPolicy from "../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json";
import Ajv2020 from "ajv/dist/2020";
import { blake3 } from "@noble/hashes/blake3.js";
import { browserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { createByteFileStagingV1 } from "../🗂️byte-file-import/🟦️.ts";
import { FileOpenSizeRefusalV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { expect, test } from "bun:test";
import { strToU8, unzipSync, zipSync } from "three/addons/libs/fflate.module.js";
import bounded from "./bounded-read.json";
import bindings from "./member-bindings.json";
import contract from "./🧬️.json";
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
    keepVerified: async blob => {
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
    keepVerified: async () => { throw new Error("unexpected write"); },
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

function observedCatalog(corrupt: boolean, mutateStaging = false, contents = manifest) {
  const mesh = new Uint8Array(bounded.meshBytes);
  mesh.set(glb);
  const words = new DataView(mesh.buffer);
  words.setUint32(8, mesh.length, true);
  const header = bounded.meshChunkHeaderOffset;
  mesh.fill(32, glb.length, header);
  words.setUint32(12, header - 20, true);
  words.setUint32(header, mesh.length - header - 8, true);
  words.setUint32(header + 4, 0x004e4942, true);
  const archive = Uint8Array.from(zipSync({ "catalog.json": strToU8(contents), "meshes/0.glb": mesh }, { level: 0 }));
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
      if (mutateStaging && part.size === mesh.length) {
        const changed = mesh.slice();
        changed[changed.length - 1] ^= 1;
        return new Blob([changed]);
      }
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
    keepVerified: async blob => {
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
    keepVerified: async () => { throw new Error("unexpected write"); },
  })).rejects.toThrow("stored-zip.invalid");
  expect(Math.max(...reads)).toBeLessThanOrEqual(bounded.maximumReadBytes);
});

test("refuses an unbound catalog without reading its large unowned member", async () => {
  const contents = JSON.stringify({ schema: "manifest", objectKinds: [{ representations: [{ url: "semio-catalog:meshes/1.glb" }] }] });
  const { file, reads } = observedCatalog(false, false, contents);
  let staged = false;
  await expect(pickPortableCatalogV1(file, "manifest", { signal: new AbortController().signal, progress() {}, keepVerified: async () => { staged = true; return reference; } })).rejects.toBeInstanceOf(PortableCatalogBindingRefusal);
  expect(staged).toBe(false);
  expect(reads.reduce((sum, length) => sum + length, 0)).toBeLessThan(1024);
});

test("binds staging to the CRC-checked member even if the second read changes", async () => {
  const { file, mesh } = observedCatalog(false, true);
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const staging = createByteFileStagingV1(store);
  let attempts = 0;
  const keepVerified: typeof staging.keepVerified = async (blob, claim, control) => {
    attempts++;
    expect(claim).toEqual({ byteSize: mesh.length, contentBlake3: Buffer.from(blake3(mesh)).toString("hex") });
    return staging.keepVerified(blob, claim, control);
  };
  await expect(pickPortableCatalogV1(file, "manifest", {
    signal: new AbortController().signal, progress() {}, keepVerified,
  })).rejects.toThrow("byte-file.content-claim");
  expect(attempts).toBe(1);
  expect(await store.holders()).toEqual([]);
  await staging.release();
});

test.each(["manifest", "block5d.catalog.geometry.v2"])("reports a typed size refusal for %s before touching the archive", async schema => {
  const maximumBytes = catalogPolicy.const.streamedArchiveBytes;
  class Unreadable extends File {
    override get size(): number { return maximumBytes + 1; }
    override slice(): Blob { throw new Error("unexpected read"); }
  }
  const picked = new Unreadable([], name);
  const keepVerified = async () => { throw new Error("unexpected stage"); };
  const error = await pickPortableCatalogV1(picked, schema, {
    signal: new AbortController().signal, progress() {}, keepVerified,
  }).catch((failure: unknown) => failure);
  expect(error).toBeInstanceOf(FileOpenSizeRefusalV1);
  expect(error).toMatchObject({ fileName: name, size: maximumBytes + 1, maximumBytes });
});

const manifestSchema = new Ajv2020().compile({
  $schema: contract.$schema, $defs: contract.$defs,
  oneOf: [{ $ref: "#/$defs/manifest3d" }, { $ref: "#/$defs/manifest5d" }],
});
for (const law of bindings) test(law.name, async () => {
  const members: Record<string, Uint8Array> = { "catalog.json": strToU8(JSON.stringify(law.manifest)) };
  const expectedReferences: Record<string, string> = {};
  for (const ordinal of law.members) {
    const member = glb.slice();
    member[member.length - 1] = ordinal % 2 === 0 && ordinal !== 0 ? 9 : 32;
    members["meshes/" + ordinal + ".glb"] = member;
    expectedReferences[String(ordinal)] = "semio-blob:" + Buffer.from(blake3(member)).toString("hex") + ":" + member.length + "b";
  }
  const archive = new File([Uint8Array.from(zipSync(members, { level: 0 }))], name);
  let staged = 0;
  const result = pickPortableCatalogV1(archive, law.manifest.schema, {
    signal: new AbortController().signal, progress() {},
    async keepVerified(blob, claim) {
      const ordinal = law.members[staged++]!;
      const member = members["meshes/" + ordinal + ".glb"]!;
      expect(new Uint8Array(await blob.arrayBuffer())).toEqual(member);
      expect(claim).toEqual({ byteSize: member.length, contentBlake3: Buffer.from(blake3(member)).toString("hex") });
      return expectedReferences[String(ordinal)]!;
    },
  });
  expect(manifestSchema(law.manifest)).toBe(true);
  if (law.accepted) {
    const picked = await result;
    expect(JSON.parse(picked.args.fileCatalogAssets)).toEqual(expectedReferences);
    expect(staged).toBe(law.members.length);
  } else {
    await expect(result).rejects.toBeInstanceOf(PortableCatalogBindingRefusal);
    expect(staged).toBe(0);
  }
});

for (const [schema, limit] of [
  ["manifest", catalogPolicy.const.manifest3dBytes],
  ["block5d.catalog.geometry.v2", catalogPolicy.const.manifest5dBytes],
] as const) test("catalog manifest admission follows the " + schema + " command", async () => {
  const representations = [{ url: "semio-catalog:meshes/0.glb" }];
  const projection = schema === "manifest" ? { objectKinds: [{ representations }] } : { representations };
  const blank = JSON.stringify({ schema, ...projection, description: "" });
  const control = {
    signal: new AbortController().signal,
    progress() {},
    keepVerified: async () => { staged++; return reference; },
  };
  let staged = 0;
  const make = (size: number) => {
    const text = JSON.stringify({ schema, ...projection, description: "x".repeat(size - blank.length) });
    return new File([Uint8Array.from(zipSync({ "catalog.json": strToU8(text), "meshes/0.glb": glb }, { level: 0 }))], name);
  };
  const admitted = await pickPortableCatalogV1(make(limit), schema, control);
  expect(new TextEncoder().encode(admitted.contents).length).toBe(limit);
  expect(staged).toBe(1);
  await expect(pickPortableCatalogV1(make(limit + 1), schema, control)).rejects.toThrow("portable-catalog.invalid");
  expect(staged).toBe(1);
});
