/** 🔺️ Lowpoly IO facet — curated stdio matrix, mirrors `import_stdio_kinds()` / `export_stdio_kinds()` in `🦀️.rs`. */
export const LOWPOLY_IMPORT_FORMATS = ["dwg", "dxf", "gltf", "json", "obj", "ply", "stl", "txt"] as const;
export const LOWPOLY_IO_FORMATS = ["dwg", "dxf", "gltf", "json", "las", "obj", "ply", "png", "stl", "txt"] as const;
export type LowpolyIoFormat = (typeof LOWPOLY_IO_FORMATS)[number];

export function lowpolyIoAcceptFilter(formats: readonly LowpolyIoFormat[] = LOWPOLY_IMPORT_FORMATS): string {
  return formats.map((format) => `.${format}`).join(",");
}

export function lowpolyIoExportMenu(formats: readonly LowpolyIoFormat[] = LOWPOLY_IO_FORMATS): ReadonlyArray<{ format: LowpolyIoFormat; label: string }> {
  return formats.map((format) => ({ format, label: format.toUpperCase() }));
}

export type LowpolyIoHostBridge = {
  exportMedia: (format: LowpolyIoFormat) => void | Promise<void>;
  importMedia: (format: LowpolyIoFormat) => void | Promise<void>;
};

let bridge: LowpolyIoHostBridge | null = null;

export function installLowpolyIoHostBridge(next: LowpolyIoHostBridge): void {
  bridge = next;
}

export async function exportLowpolyMedia(format: LowpolyIoFormat): Promise<void> {
  if (!bridge) throw new Error("lowpoly io host bridge missing — installLowpolyIoHostBridge first");
  await bridge.exportMedia(format);
}

export async function importLowpolyMedia(format: LowpolyIoFormat): Promise<void> {
  if (!bridge) throw new Error("lowpoly io host bridge missing — installLowpolyIoHostBridge first");
  await bridge.importMedia(format);
}

/** 📇️ The io rows the Rust subset registers (`📇️routes`), in the same order; `🧫️fixtures/📇️descriptor-parity.json` pins both. */
export const ioEntries = [
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.semio", standard: "v1", subset: "mesh" }, fidelity: "Lossy", sniffs: false },
  { from: { artifactKind: "s.stdio.semio", standard: "v1", subset: "mesh" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Lossy", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.gltf", standard: "2.0", subset: "*" }, fidelity: "Lossy", sniffs: false },
  { from: { artifactKind: "s.stdio.gltf", standard: "2.0", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Lossy", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.obj", standard: "3.0", subset: "*" }, fidelity: "Lossy", sniffs: false },
  { from: { artifactKind: "s.stdio.obj", standard: "3.0", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Lossy", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.ply", standard: "1.0", subset: "*" }, fidelity: "Lossy", sniffs: false },
  { from: { artifactKind: "s.stdio.ply", standard: "1.0", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Lossy", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.dwg", standard: "ac1024", subset: "*" }, fidelity: "Lossy", sniffs: false },
  { from: { artifactKind: "s.stdio.dwg", standard: "ac1024", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Lossy", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.json", standard: "rfc8259", subset: "*" }, fidelity: "Exact", sniffs: false },
  { from: { artifactKind: "s.stdio.json", standard: "rfc8259", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Exact", sniffs: true },
  { from: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, into: { artifactKind: "s.stdio.txt", standard: "utf-8", subset: "*" }, fidelity: "Exact", sniffs: false },
  { from: { artifactKind: "s.stdio.txt", standard: "utf-8", subset: "*" }, into: { artifactKind: "s.lowpoly.lowpoly", standard: "1", subset: "*" }, fidelity: "Exact", sniffs: true },
] as const;
