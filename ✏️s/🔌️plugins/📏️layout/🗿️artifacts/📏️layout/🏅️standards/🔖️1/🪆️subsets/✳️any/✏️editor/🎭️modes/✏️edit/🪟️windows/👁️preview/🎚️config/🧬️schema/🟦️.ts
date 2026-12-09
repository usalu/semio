export type LayoutPreviewFraming = { revision: number; minX: number; minY: number; maxX: number; maxY: number; padding: number };
export type LayoutPreviewCamera = { x: number; y: number; zoom: number };
export type LayoutPreviewWindowConfig = { activePageId: string; camera: LayoutPreviewCamera; framing: LayoutPreviewFraming };
export type LayoutPreviewWindowConfigPatch = { [Key in keyof LayoutPreviewWindowConfig]?: LayoutPreviewWindowConfig[Key] | null };
export type LayoutPreviewWindowConfigMutation = { kind: "update"; patch: LayoutPreviewWindowConfigPatch };

export function parseLayoutPreviewWindowConfig(value: unknown): LayoutPreviewWindowConfig {
  if (!value || typeof value !== "object") throw new Error("layout-preview-window-config-object-required");
  const record = value as Record<string, unknown>;
  const camera = record.camera as Record<string, unknown> | undefined;
  const framing = record.framing as Record<string, unknown> | undefined;
  if (typeof record.activePageId !== "string" || !camera || typeof camera.x !== "number" || typeof camera.y !== "number" || typeof camera.zoom !== "number" || camera.zoom <= 0 || !framing || !Number.isInteger(framing.revision) || (framing.revision as number) < 0 || ["minX", "minY", "maxX", "maxY", "padding"].some((key) => typeof framing[key] !== "number")) {
    throw new Error("layout-preview-window-config-invalid");
  }
  return value as LayoutPreviewWindowConfig;
}

export function applyLayoutPreviewWindowConfigMutation(base: LayoutPreviewWindowConfig, mutation: LayoutPreviewWindowConfigMutation): LayoutPreviewWindowConfig {
  if (mutation.kind !== "update" || !mutation.patch) throw new Error("layout-preview-window-config-mutation-invalid");
  return parseLayoutPreviewWindowConfig({
    activePageId: mutation.patch.activePageId ?? base.activePageId,
    camera: mutation.patch.camera ?? base.camera,
    framing: mutation.patch.framing ?? base.framing,
  });
}
