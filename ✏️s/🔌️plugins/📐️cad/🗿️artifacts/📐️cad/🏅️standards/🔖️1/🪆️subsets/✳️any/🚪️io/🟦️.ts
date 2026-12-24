/** 📐️ CAD IO facet — every list is read from the one language-neutral table `🧾️formats`, which the Rust `CAD_FORMATS` table is held to by test. */
import table from "./🧾️formats/🔣️.json";
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

export type CadIoFormat = Readonly<{ id: string; kind: string; extensions: readonly string[]; mime: string; binary: boolean; import: boolean; export: "exact" | "tessellated" | "picture" | "drawing" | null; label: Readonly<{ en: string; de: string }> }>;

export const CAD_IO_FORMATS = table.formats as readonly CadIoFormat[];
export const CAD_IO_TESSELLATION_TOLERANCE: number = table.tessellationTolerance;

const kinds = (rows: readonly CadIoFormat[]): string[] => [...new Set(rows.map((row) => row.kind))].sort();
export const CAD_IO_IMPORT_FORMATS: readonly string[] = kinds(CAD_IO_FORMATS.filter((row) => row.import));
export const CAD_IO_EXPORT_FORMATS: readonly string[] = kinds(CAD_IO_FORMATS.filter((row) => row.export !== null));

/** 🗂️ The `accept` filter of the import chooser: every extension of every importable row, sorted. */
export function cadIoAcceptFilter(): string {
  return CAD_IO_FORMATS.filter((row) => row.import).flatMap((row) => row.extensions.map((extension) => `.${extension}`)).sort().join(",");
}

/** 📏️ The limits of every CAD import route, as the language-agnostic fixture `🧪️tests/🧫️fixtures/📥️import-admission` declares them once (`maximumBytes`, `sliceBytes`, `sniffBytes`, `workingSetFactor`); Rust derives the same numbers from the framework's raw original-media ceiling. */
export type CadIoImportLimits = Readonly<{ maximumBytes: number; sliceBytes: number; sniffBytes: number; workingSetFactor: number }>;

export type CadIoImportKind = "step" | "ifc" | "obj" | "stl" | "glb" | "gltf" | "ply" | "dxf" | "scene" | "dwg";

const startsWith = (bytes: Uint8Array, text: string, offset = 0): boolean => text.length + offset <= bytes.length && [...text].every((character, index) => bytes[offset + index] === character.charCodeAt(0));

/** 🔬️ The format a file's leading bytes declare — twin of `CadImportFormat::sniff`: DWG and GLB by magic, a binary STL by its exact triangle-count size, STEP by its exchange header, PLY by its magic line, glTF text by a JSON opening that names glTF members, a scene by any other JSON opening, an ASCII STL by `solid`, DXF by its opening group and an OBJ by its first statement. */
export function cadIoSniffFormat(head: Uint8Array, total: number, limits: Pick<CadIoImportLimits, "sniffBytes">): CadIoImportKind | undefined {
  const bytes = head.subarray(0, limits.sniffBytes);
  if (startsWith(bytes, "AC10")) return "dwg";
  if (startsWith(bytes, "glTF")) return "glb";
  if (bytes.length >= 84 && total >= 84) {
    const triangles = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(80, true);
    if (total === 84 + 50 * triangles) return "stl";
  }
  let text = bytes;
  if (text[0] === 0xef && text[1] === 0xbb && text[2] === 0xbf) text = text.subarray(3);
  const isSpace = (byte: number) => byte === 0x20 || (byte >= 0x09 && byte <= 0x0d);
  let start = 0;
  while (start < text.length && isSpace(text[start]!)) start++;
  text = text.subarray(start);
  if (startsWith(text, "ISO-10303-21")) {
    const header = String.fromCharCode(...text);
    const schema = header.indexOf("FILE_SCHEMA");
    return schema >= 0 && header.slice(schema, schema + 32).includes("'IFC") ? "ifc" : "step";
  }
  if (startsWith(text, "ply\n") || startsWith(text, "ply\r")) return "ply";
  if (text[0] === 0x7b || text[0] === 0x5b) {
    const json = new TextDecoder("latin1").decode(text);
    return !json.includes("spatial.") && ['"asset"', '"accessors"', '"bufferViews"'].some((member) => json.includes(member)) ? "gltf" : "scene";
  }
  if (text.length >= 5 && new TextDecoder("latin1").decode(text.subarray(0, 5)).toLowerCase() === "solid") return "stl";
  const [code, value] = new TextDecoder("latin1").decode(text).split("\n", 2).map((line) => line.trim());
  if (value !== undefined && ((code === "0" && value === "SECTION") || code === "999")) return "dxf";
  const statements = new Set(["v", "vt", "vn", "vp", "f", "l", "p", "o", "g", "s", "mtllib", "usemtl"]);
  for (const raw of new TextDecoder("latin1").decode(text).split("\n")) {
    const line = raw.trim();
    if (line === "" || line.startsWith("#")) continue;
    return statements.has(line.split(/\s+/)[0]!) ? "obj" : undefined;
  }
  return undefined;
}

export type CadIoImportRefusal = "cad.import.oversize" | "cad.import.unknown-format";

/** ✅️ Admits one picked file by its leading bytes — twin of `admit_cad_import_bytes`. */
export function cadIoAdmitPickedFile(head: Uint8Array, total: number, limits: CadIoImportLimits): CadIoImportKind | CadIoImportRefusal {
  if (total > limits.maximumBytes) return "cad.import.oversize";
  if (total === 0) return "cad.import.unknown-format";
  return cadIoSniffFormat(head, total, limits) ?? "cad.import.unknown-format";
}

/** 🍰️ How many charged slices a file of `bytes` is read in — twin of `cad_import_slices`. */
export const cadIoImportSlices = (bytes: number, limits: Pick<CadIoImportLimits, "sliceBytes">): number => Math.ceil(bytes / limits.sliceBytes);

/** 🧠️ Whether a guest holding `resident` bytes can read and decode `bytes` more under `refusalCeiling` — twin of `cad_import_memory_admits`. */
export const cadIoImportMemoryAdmits = (bytes: number, resident: number, refusalCeiling: number, limits: Pick<CadIoImportLimits, "workingSetFactor">): boolean => resident + bytes * limits.workingSetFactor <= refusalCeiling;

/** 📖️ The calls a file of `total` bytes needs when each call is funded for `budget` slices — the call counts the fixture pins at every chunk boundary. */
export const cadIoImportReadCalls = (total: number, budget: number, limits: Pick<CadIoImportLimits, "sliceBytes">): number => Math.ceil(cadIoImportSlices(total, limits) / budget);

const CAD = parseDialectCoordinate("s.cad.cad@1/*");
const SEMIO_BREP = parseDialectCoordinate("s.stdio.semio@v1/brep");
const SEMIO_MESH = parseDialectCoordinate("s.stdio.semio@v1/mesh");
const SEMIO_DRAWING = parseDialectCoordinate("s.stdio.semio@v1/drawing");

/** 🛤️ Mirror of the Rust `hubs::io_entries`, held to `🧪️tests/🧫️fixtures/📇️descriptor-parity.json`. */
export const ioEntries: IoEntryDescriptor[] = [
  { from: CAD, into: SEMIO_BREP, fidelity: "Lossy", sniffs: false },
  { from: SEMIO_BREP, into: CAD, fidelity: "Lossy", sniffs: true },
  { from: CAD, into: SEMIO_MESH, fidelity: "Lossy", sniffs: false },
  { from: CAD, into: SEMIO_DRAWING, fidelity: "Lossy", sniffs: false },
  { from: SEMIO_DRAWING, into: CAD, fidelity: "Exact", sniffs: true },
];
