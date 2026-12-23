export type LayoutWindowFraming = { revision: number; minX: number; minY: number; maxX: number; maxY: number; padding: number };
export type LayoutCamera = { x: number; y: number; zoom: number };
export type LayoutWindowConfig = { activePageId: string; camera: LayoutCamera; framing: LayoutWindowFraming; showGuides: boolean; showMargins: boolean; showInheritedFrames: boolean; showRulers: boolean; snapping: boolean };
export type LayoutWindowConfigPatch = { [Key in keyof LayoutWindowConfig]?: LayoutWindowConfig[Key] | null };
export type LayoutWindowConfigMutation = { kind: "update"; patch: LayoutWindowConfigPatch };

export function parseLayoutWindowConfig(value: unknown): LayoutWindowConfig {
  if (!value || typeof value !== "object") throw new Error("layout-window-config-object-required");
  const record = value as Record<string, unknown>;
  const camera = record.camera as Record<string, unknown> | undefined;
  const framing = record.framing as Record<string, unknown> | undefined;
  if (typeof record.activePageId !== "string" || !camera || typeof camera.x !== "number" || typeof camera.y !== "number" || typeof camera.zoom !== "number" || camera.zoom <= 0 || !framing || !Number.isInteger(framing.revision) || (framing.revision as number) < 0 || ["minX", "minY", "maxX", "maxY", "padding"].some((key) => typeof framing[key] !== "number")) {
    throw new Error("layout-window-config-invalid");
  }
  if (typeof record.showGuides !== "boolean" || typeof record.showMargins !== "boolean" || typeof record.showInheritedFrames !== "boolean" || typeof record.showRulers !== "boolean" || typeof record.snapping !== "boolean") {
    throw new Error("layout-window-config-invalid");
  }
  return value as LayoutWindowConfig;
}

export function applyLayoutWindowConfigMutation(base: LayoutWindowConfig, mutation: LayoutWindowConfigMutation): LayoutWindowConfig {
  if (mutation.kind !== "update" || !mutation.patch) throw new Error("layout-window-config-mutation-invalid");
  return parseLayoutWindowConfig({
    activePageId: mutation.patch.activePageId ?? base.activePageId,
    camera: mutation.patch.camera ?? base.camera,
    framing: mutation.patch.framing ?? base.framing,
    showGuides: mutation.patch.showGuides ?? base.showGuides,
    showMargins: mutation.patch.showMargins ?? base.showMargins,
    showInheritedFrames: mutation.patch.showInheritedFrames ?? base.showInheritedFrames,
    showRulers: mutation.patch.showRulers ?? base.showRulers,
    snapping: mutation.patch.snapping ?? base.snapping,
  });
}
