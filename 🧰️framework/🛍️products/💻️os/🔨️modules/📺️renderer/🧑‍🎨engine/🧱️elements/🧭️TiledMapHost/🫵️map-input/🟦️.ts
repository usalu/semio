/** 🫵️ TiledMapHost input and display preferences: finger and pen tolerances and the forced-colors and higher-contrast classes. */
import type { MapTool } from "../📐️map-parsing/🟦️.ts";
import type { MapScreenPoint } from "../🔭️map-view/🟦️.ts";

export type MapKey = Pick<KeyboardEvent, "key" | "altKey" | "ctrlKey" | "metaKey" | "preventDefault" | "stopPropagation">;

/** 🎛️ The editing operations used by the map's pointer and keyboard handlers. */
export type MapEditingControl = {
  readonly tool: MapTool;
  readonly captures: boolean;
  readonly click: (point: MapScreenPoint, altKey: boolean, time: number, pointerType?: string) => void;
  readonly key: (event: MapKey) => boolean;
};

/** 🖐️ Whether a pointer is a finger or a pen, which jitter more and aim less exactly than a mouse. */
export const isCoarseMapPointer = (pointerType: string | undefined): boolean => pointerType === "touch" || pointerType === "pen";

/** ✌️ How far apart the two presses of a finishing double tap may be. */
export const MAP_DOUBLE_TAP_PX = 24;
/** ⭕️ The radius of the 44 px target on the first polygon vertex that a finger or pen tap closes. */
export const MAP_COARSE_CLOSE_PX = 22;

/** ✒️ Draft, preview and crosshair lines in system colors, and heavier when more contrast is asked for. */
export const MAP_LINE_CONTRAST_CLASS = "forced-colors:stroke-[Highlight] forced-colors:[filter:drop-shadow(0_0_1px_Canvas)] contrast-more:[stroke-width:3] [[data-contrast=more]_&]:[stroke-width:3]";
/** 🪧️ An edge around the floating legend, readout, measure and notice chips. */
export const MAP_CHIP_CONTRAST_CLASS = "forced-colors:border forced-colors:border-[CanvasText] contrast-more:border [[data-contrast=more]_&]:border";

/** 🗺️ Keeps map contrast and size limits on the stationary edge around the scrolling controls. */
export function mapChipScrollV1(frameData: Readonly<Record<`data-map-${string}`, string | undefined>>, bounds = "") {
  return { frameData, frameClassName: `pointer-events-auto ${MAP_CHIP_CONTRAST_CLASS} ${bounds}` };
}
