/** 📐️ CAD IO facet — curated stdio matrix, one list per direction; each entry has a CAD route in `🦀️.rs`. */
export const CAD_IO_IMPORT_FORMATS = ["dwg", "glb", "json", "obj", "step", "stl"] as const;
export const CAD_IO_EXPORT_FORMATS = ["dwg", "gltf", "json", "obj", "step", "stl"] as const;
export type CadIoImportFormat = (typeof CAD_IO_IMPORT_FORMATS)[number];
export type CadIoExportFormat = (typeof CAD_IO_EXPORT_FORMATS)[number];

export function cadIoAcceptFilter(formats: readonly CadIoImportFormat[] = CAD_IO_IMPORT_FORMATS): string {
  return formats.map((format) => `.${format}`).join(",");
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
