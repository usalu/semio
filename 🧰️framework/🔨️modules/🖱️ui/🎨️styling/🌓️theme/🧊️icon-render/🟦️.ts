

export type IconRenderFormat = "svg" | "png";

export type IconRenderShape = "rectangle" | "ellipse";

export type IconRenderProjection = "perspective" | "orthographic";

export interface IconRenderCamera {
  readonly position: readonly [number, number, number];
  readonly target: readonly [number, number, number];
  readonly zoom: number;
  readonly fov?: number;
  readonly up?: readonly [number, number, number];
  readonly projection?: IconRenderProjection;
}

export interface IconRenderLights {
  readonly ambientIntensity: number;
  readonly ambientColor: string;
  readonly sunAzimuth: number;
  readonly sunElevation: number;
  readonly sunIntensity: number;
  readonly sunColor: string;
}

/** 🌞️ The neutral daylight of a request that names no lights, as a line drawing does. */
export const ICON_RENDER_DEFAULT_LIGHTS: IconRenderLights = { ambientIntensity: 1.15, ambientColor: "#ffffff", sunAzimuth: 45, sunElevation: 45, sunIntensity: 0.85, sunColor: "#ffffff" };

export interface IconRenderMaterial {
  readonly color?: string;
  readonly metalness?: number;
  readonly roughness?: number;
  readonly emissive?: string;
  readonly emissiveIntensity?: number;
  /** ✏️ GLB mesh edge outline color for SVG/PNG icon shots (`none`/`transparent` disables outlines). */
  readonly stroke?: string;
}

/** 🎯️ Frames the loaded asset before rendering: the camera keeps its viewing direction and zoom,
 * re-targets the asset's bounding-sphere centre and backs off so the sphere fits the frame with `padding`
 * (the icon twin of the world-3d fit lane, so an icon shows what a centred scene shows). */
export interface IconRenderFit {
  readonly enabled: boolean;
  readonly padding?: number;
}

/** 🧊️ An asset instance in world coordinates; rotation is an xyzw quaternion. */
export interface IconRenderTransform {
  readonly position:readonly [number,number,number];
  readonly rotation:readonly [number,number,number,number];
  readonly scale:readonly [number,number,number];
}

export type IconRenderFillStyle = "shaded" | "flat" | "tones";

/** 🗂️ Restyles the lines and fills of one source layer; `source` is unique within a drawing. */
export interface IconRenderLayerMapping {
  readonly source: string;
  readonly target?: string;
  readonly color?: string;
  readonly width?: number;
  readonly fillColor?: string;
  readonly opacity?: number;
  readonly visible?: boolean;
}

export interface IconRenderDrawing {
  readonly background?: boolean;
  readonly fill?: boolean;
  readonly fillColor?: string;
  readonly fillOpacity?: number;
  readonly visibleLines?: boolean;
  readonly hiddenLines?: boolean;
  readonly outlineLines?: boolean;
  readonly visibleColor?: string;
  readonly hiddenColor?: string;
  readonly outlineColor?: string;
  readonly visibleWidth?: number;
  readonly hiddenWidth?: number;
  readonly outlineWidth?: number;
  readonly lineEasing?: number;
  readonly creaseAngle?: number;
  readonly intersectionLines?: boolean;
  readonly fillStyle?: IconRenderFillStyle;
  readonly fillTones?: number;
  readonly layerMappings?: readonly IconRenderLayerMapping[];
  /** 🪓️ Stroke width of cut outlines, twice the outline width when absent. */
  readonly sectionWidth?: number;
}

export type IconRenderHatch = "none" | "solid" | "lines" | "cross";

/**
 * 🔪️ A section cut in world space: the half space the normal points to is removed. Caps are painted `fill`, or half
 * the surface colour, solid or as hatch ink over a blank face.
 */
export interface IconRenderSection {
  readonly origin: readonly [number, number, number];
  readonly normal: readonly [number, number, number];
  readonly hatch: IconRenderHatch;
  readonly fill?: string;
}

/** 🧩️ One placed source with its own face opacity multiplier. */
export interface IconRenderInstance {
  readonly id: string;
  readonly assetUrl: string;
  readonly transform?: IconRenderTransform;
  readonly opacity?: number;
  readonly role?: "subject" | "cutter";
}

/** 🎞️ One model or an ordered assembly, with shared projection and output settings. */
export type IconRenderRequest = (
  | { readonly assetUrl: string; readonly transform?: IconRenderTransform; readonly sources?: never }
  | { readonly sources: readonly IconRenderInstance[]; readonly assetUrl?: never; readonly transform?: never }
) & {
  readonly camera: IconRenderCamera;
  readonly fit?: IconRenderFit;
  /** 💡️ Absent: {@link ICON_RENDER_DEFAULT_LIGHTS}. */
  readonly lights?: IconRenderLights;
  readonly width: number;
  readonly height: number;
  /** 📏️ Dots per inch of the sheet, 96 when absent: it sets the millimetre size, the PNG density and the line scale. */
  readonly resolution?: number;
  /** 🗺️ Denominator of the drawing scale 1:n of a parallel projection; model units are metres. */
  readonly scale?: number;
  readonly format: IconRenderFormat;
  readonly shape?: IconRenderShape;
  readonly background?: string;
  readonly shadowEnabled?: boolean;
  readonly shadowOpacity?: number;
  readonly shadowSoftness?: number;
  readonly drawing?: IconRenderDrawing;
  readonly section?: IconRenderSection;
  readonly material?: IconRenderMaterial;
};

export interface IconRenderResult {
  readonly dataUrl: string;
  readonly svgMarkup?: string;
  readonly diagnostics?: readonly { readonly code: "source-mesh-approximation" | "native-bore-fallback" | "texture-mask-approximation" }[];
}

export type IconRenderExportResult = Pick<IconRenderResult, "diagnostics"> & (
  | { readonly format: "svg"; readonly svgMarkup: string }
  | { readonly format: "png"; readonly png: Blob }
);

export interface IconRenderPort {
  render(request: IconRenderRequest, signal?: AbortSignal, progress?: (completed: number, total: number) => void, options?: { readonly rasterPreview?: boolean }): Promise<IconRenderResult>;
  renderExport?(request: IconRenderRequest, signal?: AbortSignal, progress?: (completed: number, total: number) => void): Promise<IconRenderExportResult>;
}
