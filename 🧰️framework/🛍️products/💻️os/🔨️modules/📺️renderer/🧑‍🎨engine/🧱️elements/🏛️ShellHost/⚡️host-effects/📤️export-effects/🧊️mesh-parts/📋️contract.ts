/** 📋️ Lightweight mesh export identification and refusal. */
export const MESH_PARTS_MEDIA_TYPE = "application/vnd.semio.mesh-parts+json";
/** 🚫️ A part whose geometry is missing or unreadable; nothing is written. */
export class MeshPartFaultV1 extends Error {
  readonly part: string;

  constructor(part: string, cause?: unknown) {
    super(`mesh-parts.unreadable:${part}`, { cause });
    this.name = "MeshPartFaultV1";
    this.part = part;
  }
}

/** 🗣️ What a person is told about {@link MeshPartFaultV1}. */
export const meshPartFaultTextV1 = (part: string): Readonly<{ en: string; de: string }> => ({
  en: `Nothing was exported: the geometry of “${part}” is missing or unreadable.`,
  de: `Nichts wurde exportiert: Die Geometrie von „${part}“ fehlt oder ist unlesbar.`,
});
