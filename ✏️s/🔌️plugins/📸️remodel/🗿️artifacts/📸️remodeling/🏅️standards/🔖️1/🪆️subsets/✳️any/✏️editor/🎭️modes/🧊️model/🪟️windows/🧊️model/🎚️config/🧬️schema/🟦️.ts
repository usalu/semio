import { parseViewport3dOrbit, type Viewport3dOrbit } from "@semio-tech/framework/ui/viewport/3d/schema";

/** 🧬️ Remodeling model-window layer visibility. */
export interface RemodelingLayerVisibility {
  mesh: boolean;
  dense?: boolean;
  sparse?: boolean;
  cameras?: boolean;
  gcps: boolean;
  motion: boolean;
}

/** 🧬️ The operation and values of the mesh-editing tool. */
export interface RemodelingMeshEditSettings {
  operation: "simplify" | "smooth" | "fillHoles" | "removeSmall" | "keepLargest" | "flipNormals" | "crop" | "deleteFaces";
  targetTriangles: number;
  iterations: number;
  lambda: number;
  mu: number;
  maxRimVertices: number;
  minTriangles: number;
  faces: string;
  faceMesh: string;
}

/** 🧬️ The display mode and whether the window looks through the camera of the time cursor. */
export interface RemodelingModelView {
  representation?: "" | "components" | "reconstruction";
  display: "solid" | "wireframe" | "textured" | "normals";
  viewing: boolean;
  selectedOccurrence: string;
}

/** 🧬️ Exact Remodeling Model window configuration. */
export interface RemodelingModelWindowConfig {
  camera: Viewport3dOrbit;
  layers: RemodelingLayerVisibility;
  meshEdit?: RemodelingMeshEditSettings;
  view?: RemodelingModelView;
}

/** 🧬️ A change to one Model window field. */
export type RemodelingModelWindowConfigMutation = { kind: "set-camera"; camera: Viewport3dOrbit } | { kind: "set-layers"; layers: RemodelingLayerVisibility } | { kind: "set-mesh-edit"; settings: RemodelingMeshEditSettings } | { kind: "set-view"; view: RemodelingModelView };

/** 🧬️ Parses one exact Remodeling Model-window configuration. */
export function parseRemodelingModelWindowConfig(value: unknown): RemodelingModelWindowConfig {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError("Remodeling Model window config must be an object");
  const row = value as Record<string, unknown>;
  for (const key of Object.keys(row)) if (key !== "camera" && key !== "layers" && key !== "meshEdit" && key !== "view") throw new TypeError(`Remodeling Model window config.${key} is unknown`);
  if (row.layers === null || typeof row.layers !== "object" || Array.isArray(row.layers)) throw new TypeError("Remodeling Model window layers must be an object");
  const layers = row.layers as Record<string, unknown>;
  const layerKeys = ["mesh", "dense", "sparse", "cameras", "gcps", "motion"] as const;
  for (const key of Object.keys(layers)) if (!layerKeys.includes(key as typeof layerKeys[number])) throw new TypeError(`Remodeling Model window layers.${key} is unknown`);
  const optional: readonly string[] = ["dense", "sparse", "cameras"];
  for (const key of layerKeys) if (typeof layers[key] !== "boolean" && !(optional.includes(key) && layers[key] === undefined)) throw new TypeError(`Remodeling Model window layers.${key} must be boolean`);
  const meshEdit = row.meshEdit === undefined ? {} : { meshEdit: row.meshEdit as RemodelingMeshEditSettings };
  const view = row.view === undefined ? {} : { view: row.view as RemodelingModelView };
  return { camera: parseViewport3dOrbit(row.camera), layers: layers as unknown as RemodelingLayerVisibility, ...meshEdit, ...view };
}

/** 🔁️ Applies one Model window configuration mutation. */
export const applyRemodelingModelWindowConfigMutation = (base: RemodelingModelWindowConfig, mutation: RemodelingModelWindowConfigMutation): RemodelingModelWindowConfig => mutation.kind === "set-camera" ? { ...structuredClone(base), camera: structuredClone(mutation.camera) } : mutation.kind === "set-layers" ? { ...structuredClone(base), layers: structuredClone(mutation.layers) } : mutation.kind === "set-mesh-edit" ? { ...structuredClone(base), meshEdit: structuredClone(mutation.settings) } : { ...structuredClone(base), view: structuredClone(mutation.view) };
