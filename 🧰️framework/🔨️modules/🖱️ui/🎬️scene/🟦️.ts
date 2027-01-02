// #region 🎬️Scene
/// <reference types="vitest/importMeta" />

export * from "./✂️text-splice/🟦️.ts";
export * from "./📏️world3d-modelling/🟦️.ts";

export * from "./🧬️schema/🧩️block-list/🟦️.ts";
// #endregion 🎬️Scene

export { fitCanvasFrame, NO_CANVAS_FRAME_INSETS, type Canvas2dFraming, type Canvas2dFrameCamera, type Canvas2dFrameInsets } from "./📷️framing/🟦️.ts";
export { parseTextOverlay, textOverlayAdmits, textOverlayCaret, textOverlayCaretSegment, textOverlayLine, textOverlayLineBounds, textOverlayOffsetAt, textOverlayPlacement, textOverlaySelection, textOverlaySelectionPieces, textOverlayVertical, TextOverlaySession, type TextOverlay, type TextOverlayActions, type TextOverlayChord, type TextOverlayAlign, type TextOverlayCaret, type TextOverlayEscape, type TextOverlayEvent, type TextOverlayLine, type TextOverlayPoint, type TextOverlayStop, type TextOverlayStyle } from "./🔤️text-overlay/🟦️.ts";
export { PAINT2D_SCENE_LANES, paint2dSceneFromLanes } from "./🛤️lanes/🟦️.ts";
export type { Canvas2dScene, Paint2dScene, Paint2dEditingOptions, Paint2dImageGrid, TableScene } from "./📄️documents/🟦️.ts";
export { world3dCommittedRevisionV1, type World3dScene } from "./🌐️world3d/🟦️.ts";
