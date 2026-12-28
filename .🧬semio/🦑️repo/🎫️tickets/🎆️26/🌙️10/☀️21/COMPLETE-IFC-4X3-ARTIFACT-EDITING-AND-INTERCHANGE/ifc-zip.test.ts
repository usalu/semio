import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Zip, ZipDeflate, unzipSync, zipSync } from "fflate";
import vector from "./ifc-zip.json";

const { openIfcZip, unwrapIfcFile, writeIfcZip } = await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-zip.ts")).href);
const native = new Uint8Array(await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc")));

async function streamed(): Promise<Blob> {
  const output: BlobPart[] = [];
  return await new Promise((resolve, reject) => {
    const zip = new Zip((error, chunk, last) => {
      if (error) reject(error);
      else {
        output.push(new Uint8Array(chunk));
        if (last) resolve(new Blob(output));
      }
    });
    const data = new ZipDeflate(vector.name, { level: 6 });
    zip.add(data);
    data.push(native, true);
    zip.end();
  });
}

test("single-member IFCZIP preserves the original IFC bytes against independent fflate", async () => {
  const plain = new Blob([native]);
  expect((await unwrapIfcFile(plain, "sample.ifc", {})).source).toBe(plain);
  expect((await unwrapIfcFile(await streamed(), "native.upload", {})).name).toBe(vector.name);
  const archives = [new Blob([new Uint8Array(zipSync({ [vector.name]: native }, { level: 0 }))]),
    new Blob([new Uint8Array(zipSync({ [vector.name]: native }, { level: 6 }))]), await streamed()];
  for (const [index, archive] of archives.entries()) {
    const oracle = unzipSync(new Uint8Array(await archive.arrayBuffer()));
    const observed = await openIfcZip(archive);
    expect(observed.name).toBe(vector.name);
    expect(new Uint8Array(await observed.source.arrayBuffer())).toEqual(oracle[vector.name]!);
    expect(Object.keys(oracle)).toEqual([vector.name]);
    expect(vector.types[index]).toBeDefined();
  }
});

test("IFCZIP rejects ambiguous members, changed payload, and cancellation", async () => {
  for (const filename of vector.unsupported) {
    await expect(openIfcZip(new Blob([new Uint8Array(zipSync({ [filename]: native }))]))).rejects.toThrow();
  }
  const multiple = zipSync({ [vector.name]: native, "other.ifc": native });
  await expect(openIfcZip(new Blob([new Uint8Array(multiple)]))).rejects.toThrow();
  const corrupt = zipSync({ [vector.name]: native }, { level: 0 });
  const directory = new DataView(corrupt.buffer, corrupt.byteOffset, corrupt.byteLength);
  const localStart = 30 + directory.getUint16(26, true) + directory.getUint16(28, true);
  corrupt[localStart] = corrupt[localStart]! ^ 1;
  await expect(openIfcZip(new Blob([new Uint8Array(corrupt)]))).rejects.toThrow();
  const tooBig = zipSync({ [vector.name]: native }, { level: 6 });
  const metadata = new DataView(tooBig.buffer, tooBig.byteOffset, tooBig.byteLength);
  const central = metadata.getUint32(tooBig.length - 22 + 16, true);
  metadata.setUint32(central + 24, 268435457, true);
  await expect(openIfcZip(new Blob([new Uint8Array(tooBig)]))).rejects.toThrow("model size limit");
  const refusal = new Error("cancel IFC ZIP");
  const abort = new AbortController();
  abort.abort(refusal);
  await expect(openIfcZip(await streamed(), { signal: abort.signal })).rejects.toBe(refusal);
});

test("the archive writer preserves a single native member through both ZIP methods", async () => {
  for (const [source, method] of [[native, 8], [new Uint8Array([65]), 0]] as const) {
    const blob = new Blob([source]);
    const archive = await writeIfcZip(blob, vector.name);
    const bytes = new Uint8Array(await archive.arrayBuffer());
    expect(new DataView(bytes.buffer).getUint16(8, true)).toBe(method);
    const oracle = unzipSync(bytes);
    expect(Object.keys(oracle)).toEqual([vector.name]);
    expect(oracle[vector.name]).toEqual(source);
    expect(new Uint8Array(await (await openIfcZip(archive)).source.arrayBuffer())).toEqual(source);
    expect(new Uint8Array(await (await writeIfcZip(blob, vector.name)).arrayBuffer())).toEqual(bytes);
  }
  await expect(writeIfcZip(new Blob([native]), "nested/" + vector.name)).rejects.toThrow("root .ifc filename");
});

test("cancelling during compression returns no partially exported archive", async () => {
  const control = new AbortController();
  const refusal = new Error("cancel IFC ZIP during checksum");
  const source = new Blob([new Uint8Array(1024 * 1024)]);
  const progress: number[] = [];
  await expect(writeIfcZip(source, vector.name, {
    signal: control.signal,
    progress: event => {
      progress.push(event.completed);
      if (event.completed > 0) control.abort(refusal);
    },
  })).rejects.toBe(refusal);
  expect(progress[0]).toBe(0);
  expect(progress[1]).toBeGreaterThan(0);
  expect(progress[1]).toBeLessThan(source.size);
});
