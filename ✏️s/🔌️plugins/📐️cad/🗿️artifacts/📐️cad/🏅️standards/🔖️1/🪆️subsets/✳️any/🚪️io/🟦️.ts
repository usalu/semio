/** 📐️ CAD IO facet — curated stdio matrix, one list per direction; each entry has a CAD route in `🦀️.rs`. */
export const CAD_IO_IMPORT_FORMATS = ["dwg", "glb", "json", "obj", "step", "stl"] as const;
export const CAD_IO_EXPORT_FORMATS = ["dwg", "gltf", "json", "obj", "step", "stl"] as const;
export type CadIoImportFormat = (typeof CAD_IO_IMPORT_FORMATS)[number];
export type CadIoExportFormat = (typeof CAD_IO_EXPORT_FORMATS)[number];

/** 🗂️ The extensions each import kind is read from; mirrors `CadImportFormat::extensions` (the language-agnostic `accept` fixture pins both). */
export const CAD_IO_IMPORT_EXTENSIONS: Readonly<Record<CadIoImportFormat, readonly string[]>> = { dwg: ["dwg"], glb: ["glb"], json: ["json"], obj: ["obj"], step: ["step", "stp"], stl: ["stl"] };

export function cadIoAcceptFilter(formats: readonly CadIoImportFormat[] = CAD_IO_IMPORT_FORMATS): string {
  return formats.flatMap((format) => CAD_IO_IMPORT_EXTENSIONS[format].map((extension) => `.${extension}`)).sort().join(",");
}

export function cadIoExportMenu(formats: readonly CadIoExportFormat[] = CAD_IO_EXPORT_FORMATS): ReadonlyArray<{ format: CadIoExportFormat; label: string }> {
  return formats.map((format) => ({ format, label: format.toUpperCase() }));
}

export type CadIoHostBridge = {
  exportMedia: (format: CadIoExportFormat) => void | Promise<void>;
  importMedia: (format: CadIoImportFormat) => void | Promise<void>;
};

let bridge: CadIoHostBridge | null = null;

export function installCadIoHostBridge(next: CadIoHostBridge): void {
  bridge = next;
}

export async function exportCadMedia(format: CadIoExportFormat): Promise<void> {
  if (!bridge) throw new Error("cad io host bridge missing — installCadIoHostBridge first");
  await bridge.exportMedia(format);
}

export async function importCadMedia(format: CadIoImportFormat): Promise<void> {
  if (!bridge) throw new Error("cad io host bridge missing — installCadIoHostBridge first");
  await bridge.importMedia(format);
}

/** 📏️ The limits of every CAD import route, as the language-agnostic fixture `🧪️tests/🧫️fixtures/📥️import-admission` declares them once (`maximumBytes`, `sliceBytes`, `sniffBytes`, `workingSetFactor`); Rust derives the same numbers from the framework's raw original-media ceiling. */
export type CadIoImportLimits = Readonly<{ maximumBytes: number; sliceBytes: number; sniffBytes: number; workingSetFactor: number }>;

export type CadIoImportKind = "step" | "obj" | "stl" | "glb" | "scene" | "dwg";

const startsWith = (bytes: Uint8Array, text: string, offset = 0): boolean => text.length + offset <= bytes.length && [...text].every((character, index) => bytes[offset + index] === character.charCodeAt(0));

/** 🔬️ The format a file's leading bytes declare — twin of `CadImportFormat::sniff`: DWG and GLB by magic, a binary STL by its exact triangle-count size, STEP by its exchange header, a scene by its JSON opening, an ASCII STL by `solid` and an OBJ by its first statement. */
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
  if (startsWith(text, "ISO-10303-21")) return "step";
  if (text[0] === 0x7b || text[0] === 0x5b) return "scene";
  if (text.length >= 5 && new TextDecoder("latin1").decode(text.subarray(0, 5)).toLowerCase() === "solid") return "stl";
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
