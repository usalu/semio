/** 🎚️ The persisted app config of a Layout session: the handles of the Transform tool's gumball and the last find and replace. */
export interface LayoutConfig {
  /** 🎛️ @state config */
  transformMoveAxes: boolean;
  /** 🎛️ @state config */
  transformRotate: boolean;
  /** 🎛️ @state config */
  transformScaleAxes: boolean;
  /** 🎛️ @state config */
  transformScaleUniform: boolean;
  /** 🔎️ @state config */
  find: string;
}

export const TRANSFORM_HANDLES = ["move-axes", "rotate", "scale-axes", "scale-uniform"] as const;
export type TransformHandle = (typeof TRANSFORM_HANDLES)[number];
export type LayoutConfigMutation = { kind: "set-transform-handle"; handle: TransformHandle; enabled: boolean } | { kind: "set-find"; find: string };

const KEYS: Record<TransformHandle, Exclude<keyof LayoutConfig, "find">> = {
  "move-axes": "transformMoveAxes",
  rotate: "transformRotate",
  "scale-axes": "transformScaleAxes",
  "scale-uniform": "transformScaleUniform",
};

export const defaultLayoutConfig = (): LayoutConfig => ({ transformMoveAxes: true, transformRotate: true, transformScaleAxes: true, transformScaleUniform: true, find: "" });

export function parseLayoutConfig(value: unknown): LayoutConfig {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("layout-config-object-required");
  const record = value as Record<string, unknown>;
  const keys = Object.values(KEYS);
  if (Object.keys(record).some((key) => key !== "find" && !(keys as string[]).includes(key)) || keys.some((key) => typeof record[key] !== "boolean") || typeof record.find !== "string") throw new Error("layout-config-invalid");
  return value as LayoutConfig;
}

export function applyLayoutConfigMutation(base: LayoutConfig, mutation: LayoutConfigMutation): LayoutConfig {
  if (mutation.kind === "set-find" && typeof mutation.find === "string") return parseLayoutConfig({ ...base, find: mutation.find });
  if (mutation.kind !== "set-transform-handle" || !(mutation.handle in KEYS) || typeof mutation.enabled !== "boolean") throw new Error("layout-config-mutation-invalid");
  return parseLayoutConfig({ ...base, [KEYS[mutation.handle]]: mutation.enabled });
}

export function visibleTransformHandles(config: LayoutConfig): Record<"moveAxes" | "rotate" | "scaleAxes" | "scaleUniform", boolean> {
  return { moveAxes: config.transformMoveAxes, rotate: config.transformRotate, scaleAxes: config.transformScaleAxes, scaleUniform: config.transformScaleUniform };
}
