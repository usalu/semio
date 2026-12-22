import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import { CAD_IO_EXPORT_FORMATS, CAD_IO_IMPORT_FORMATS, cadIoAcceptFilter, cadIoAdmitPickedFile, cadIoImportMemoryAdmits, cadIoImportReadCalls, cadIoImportSlices, cadIoSniffFormat, type CadIoImportLimits } from "../../🟦️.ts";

const declared = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/🚪️io/🧾️declared-formats/🔣️.json"), "utf8")) as { import: string[]; export: string[] };

test("the TypeScript io facet lists exactly the formats the language-agnostic fixture declares", () => {
  expect<string[]>([...CAD_IO_IMPORT_FORMATS]).toEqual(declared.import);
  expect<string[]>([...CAD_IO_EXPORT_FORMATS]).toEqual(declared.export);
});

test("ifc and png have no CAD route and are not offered", () => {
  for (const format of ["ifc", "png"]) {
    expect(cadIoAcceptFilter().split(",")).not.toContain(`.${format}`);
    expect<string[]>([...CAD_IO_EXPORT_FORMATS]).not.toContain(format);
  }
});

test("the accept filter follows the import direction", () => {
  expect(cadIoAcceptFilter()).toBe(".dwg,.glb,.json,.obj,.step,.stl,.stp");
});

test("the Rust export table offers every declared export kind but the scene document, step first", () => {
  const source = readFileSync(resolve(import.meta.dir, "../../🦀️.rs"), "utf8");
  const table = source.slice(source.indexOf("pub static CAD_SOLID_EXPORT_FORMATS"));
  const ids = [...table.slice(0, table.indexOf("];")).matchAll(/CadSolidExportFormat \{ id: "([a-z0-9]+)"/g)].map((match) => match[1]);
  expect(ids[0]).toBe("step");
  expect([...ids].sort()).toEqual(declared.export.filter((format) => format !== "json"));
});

test("the Rust declaration and the fixture agree", () => {
  const source = readFileSync(resolve(import.meta.dir, "../../../🧬️schema/📸️snapshot/🦀️.rs"), "utf8");
  const list = (name: string) => [...source.match(new RegExp(`${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`))![1]!.matchAll(/"([a-z0-9]+)"/g)].map((match) => match[1]);
  expect(list("CAD_IMPORT_STDIO_KINDS")).toEqual(declared.import);
  expect(list("CAD_EXPORT_STDIO_KINDS")).toEqual(declared.export);
});

test("Open File's accepted extensions equal the declared import kinds, with a language-agnostic admission case per kind", () => {
  const admission = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/📥️import-admission/🔣️.json"), "utf8")) as { kinds: Record<string, string[]>; accept: string[]; admission: { name: string; outcome: string }[] };
  expect(Object.keys(admission.kinds)).toEqual(declared.import);
  expect(cadIoAcceptFilter().split(",")).toEqual(admission.accept);
  for (const [kind, names] of Object.entries(admission.kinds)) {
    for (const name of names) expect(cadIoAcceptFilter().split(",")).toContain(`.${name.toLowerCase().split(".").pop()}`);
    expect(names.length, kind).toBeGreaterThan(0);
  }
  expect(admission.admission.filter((entry) => ["step", "obj", "stl", "glb", "scene", "dwg"].includes(entry.outcome)).length).toBeGreaterThanOrEqual(6);
});

//#region 📥️LargeImport
const fixtureDir = resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/📥️import-admission");
type LargeCase = { id: string; format: string; decode: string; generator: Record<string, unknown>; bytes: number; sha256: string };
const large = JSON.parse(readFileSync(resolve(fixtureDir, "🔣️.json"), "utf8")) as CadImportFixture;
type CadImportFixture = CadIoImportLimits & {
  sniff: { id: string; hex: string; total: number; outcome: string | null }[];
  pickedAdmission: { id: string; hex: string; total: number; outcome: string }[];
  slices: { bytes: number; slices: number }[];
  reads: { total: number; budget: number; calls: number }[];
  memory: { id: string; bytes: number; resident: number; refusalCeiling: number; admits: boolean }[];
  large: LargeCase[];
};
const unhex = (hex: string) => Uint8Array.from({ length: hex.length / 2 }, (_, index) => parseInt(hex.slice(index * 2, index * 2 + 2), 16));

/** 🧊️ Cube-surface lattice and its outward triangles in the fixture's one enumeration order. */
function cubeSurface(cells: number): { vertices: number[][]; triangles: number[][] } {
  const index = new Map<string, number>();
  const vertices: number[][] = [];
  for (let z = 0; z <= cells; z++) for (let y = 0; y <= cells; y++) for (let x = 0; x <= cells; x++) {
    if ([x, y, z].some((coordinate) => coordinate === 0 || coordinate === cells)) { vertices.push([x, y, z]); index.set(`${x},${y},${z}`, vertices.length); }
  }
  const triangles: number[][] = [];
  for (let fixed = 0; fixed < 3; fixed++) {
    const [first, second] = [0, 1, 2].filter((axis) => axis !== fixed) as [number, number];
    const sign = (first === 0 && second === 1) || (first === 1 && second === 2) ? 1 : -1;
    for (const side of [0, cells]) {
      const flip = sign !== (side === cells ? 1 : -1);
      for (let u = 0; u < cells; u++) for (let v = 0; v < cells; v++) {
        const point = (du: number, dv: number) => { const corner = [0, 0, 0]; corner[fixed] = side; corner[first] = u + du; corner[second] = v + dv; return index.get(corner.join(","))!; };
        const [a, b, c, d] = [point(0, 0), point(1, 0), point(1, 1), point(0, 1)] as [number, number, number, number];
        if (flip) triangles.push([a, c, b], [a, d, c]); else triangles.push([a, b, c], [a, c, d]);
      }
    }
  }
  return { vertices, triangles };
}

const concat = (parts: Uint8Array[]): Uint8Array => { const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0)); let offset = 0; for (const part of parts) { out.set(part, offset); offset += part.length; } return out; };
const ascii = (text: string) => new TextEncoder().encode(text);

function generate(spec: Record<string, unknown>): Uint8Array {
  const cells = spec.cells as number;
  switch (spec.kind) {
    case "cube-surface-obj": {
      const { vertices, triangles } = cubeSurface(cells);
      return ascii(vertices.map(([x, y, z]) => `v ${x} ${y} ${z}\n`).join("") + triangles.map(([a, b, c]) => `f ${a} ${b} ${c}\n`).join(""));
    }
    case "cube-surface-stl-binary": {
      const { vertices, triangles } = cubeSurface(cells);
      const out = new Uint8Array(84 + 50 * triangles.length);
      out.set(ascii("semio cad large import fixture"));
      const view = new DataView(out.buffer);
      view.setUint32(80, triangles.length, true);
      triangles.forEach((triangle, t) => { let at = 84 + 50 * t + 12; for (const corner of triangle) for (const coordinate of vertices[corner - 1]!) { view.setFloat32(at, coordinate, true); at += 4; } });
      return out;
    }
    case "cube-surface-glb": {
      const { vertices, triangles } = cubeSurface(cells);
      const v = vertices.length, t = triangles.length;
      const body = new Uint8Array(v * 12 + t * 12);
      const view = new DataView(body.buffer);
      vertices.forEach((vertex, i) => vertex.forEach((coordinate, k) => view.setFloat32(i * 12 + k * 4, coordinate, true)));
      triangles.forEach((triangle, i) => triangle.forEach((corner, k) => view.setUint32(v * 12 + i * 12 + k * 4, corner - 1, true)));
      const json = `{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"mode":4}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":${v},"type":"VEC3","min":[0,0,0],"max":[${cells},${cells},${cells}]},{"bufferView":1,"componentType":5125,"count":${t * 3},"type":"SCALAR"}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":${v * 12},"target":34962},{"buffer":0,"byteOffset":${v * 12},"byteLength":${t * 12},"target":34963}],"buffers":[{"byteLength":${body.length}}]}`;
      const text = ascii(json + " ".repeat((4 - (json.length % 4)) % 4));
      const header = new Uint8Array(12 + 8);
      const head = new DataView(header.buffer);
      header.set(ascii("glTF")); head.setUint32(4, 2, true); head.setUint32(8, 12 + 8 + text.length + 8 + body.length, true); head.setUint32(12, text.length, true); header.set(ascii("JSON"), 16);
      const binHeader = new Uint8Array(8);
      new DataView(binHeader.buffer).setUint32(0, body.length, true); binHeader.set(ascii("BIN\0"), 4);
      return concat([header, text, binHeader, body]);
    }
    case "step-padded": {
      const base = readFileSync(resolve(fixtureDir, spec.base as string));
      const tail = "ENDSEC;\nEND-ISO-10303-21;\n";
      const text = base.toString("latin1");
      if (!text.endsWith(tail)) throw new Error("base STEP ends unexpectedly");
      let padding = "";
      for (let entity = 0; entity < (spec.padEntities as number); entity++) padding += `#${1_000_000 + entity}=CARTESIAN_POINT('',(0.,0.,0.));\n`;
      return concat([new Uint8Array(base.subarray(0, base.length - tail.length)), ascii(padding + tail)]);
    }
    case "padded-text": { const base = ascii(spec.base as string); const out = new Uint8Array(spec.bytes as number).fill((spec.padByte as string).charCodeAt(0)); out.set(base); return out; }
    case "padded-bytes": { const out = new Uint8Array(spec.bytes as number).fill(spec.fill as number); out.set(ascii(spec.head as string)); return out; }
    default: throw new Error(`unknown generator ${String(spec.kind)}`);
  }
}

test("the import limits the TypeScript twin reads are the fixture's, declared once", () => {
  expect(large.maximumBytes).toBe(8 * 1024 * 1024);
  expect(large.sliceBytes).toBe(4096);
  const source = readFileSync(resolve(import.meta.dir, "../../🛡️import-admission/🦀️.rs"), "utf8");
  expect(source).toContain("pub const CAD_IMPORT_MAXIMUM_BYTES: usize = semio_plugin::original_media::RAW_MEDIA_BYTES;");
  expect(source).toContain(`pub const CAD_IMPORT_SLICE_BYTES: usize = ${large.sliceBytes};`);
  expect(source).toContain(`pub const CAD_IMPORT_SNIFF_BYTES: usize = ${large.sniffBytes};`);
  expect(source).toContain(`pub const CAD_IMPORT_WORKING_SET_FACTOR: usize = ${large.workingSetFactor};`);
});

test("format sniffing, picked admission, slices, chunk-boundary read calls and memory admission follow the fixture", () => {
  for (const entry of large.sniff) expect<string | null>(cadIoSniffFormat(unhex(entry.hex), entry.total, large) ?? null, entry.id).toBe(entry.outcome);
  for (const entry of large.pickedAdmission) expect<string>(cadIoAdmitPickedFile(unhex(entry.hex), entry.total, large), entry.id).toBe(entry.outcome);
  for (const entry of large.slices) expect(cadIoImportSlices(entry.bytes, large)).toBe(entry.slices);
  for (const entry of large.reads) expect(cadIoImportReadCalls(entry.total, entry.budget, large), `${entry.total} at ${entry.budget}`).toBe(entry.calls);
  for (const entry of large.memory) expect(cadIoImportMemoryAdmits(entry.bytes, entry.resident, entry.refusalCeiling, large), entry.id).toBe(entry.admits);
});

test("every large file class is generated byte for byte like the Python oracle and recognised from its leading bytes", () => {
  expect(large.large.map((entry) => entry.format).sort()).toEqual(["dwg", "glb", "obj", "scene", "step", "stl"]);
  for (const entry of large.large) {
    const bytes = generate(entry.generator);
    expect(bytes.length, entry.id).toBeGreaterThan(1024 * 1024);
    expect(bytes.length, entry.id).toBe(entry.bytes);
    expect(createHash("sha256").update(bytes).digest("hex"), entry.id).toBe(entry.sha256);
    expect<string>(cadIoAdmitPickedFile(bytes.subarray(0, large.sniffBytes), bytes.length, large), entry.id).toBe(entry.format);
    expect(cadIoImportSlices(bytes.length, large)).toBe(Math.ceil(bytes.length / 4096));
  }
});
//#endregion 📥️LargeImport
