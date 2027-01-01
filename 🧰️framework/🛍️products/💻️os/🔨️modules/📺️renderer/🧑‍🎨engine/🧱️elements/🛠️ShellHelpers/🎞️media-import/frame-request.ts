import type { MediaImportNoticeV1 } from "./📣️notices/🟦️.ts";

/** ⏹️ Progress, notices and cancellation for one media decode. */
export type MediaFramesRunV1 = { readonly signal: AbortSignal; readonly frame: (completed: number, total: number) => void; readonly notify?: (notice: MediaImportNoticeV1) => void };

/** 🎞️ The operation and sampling fields that every media decode tier receives. */
export type RequestMediaFramesArgs = {
  readonly frameAction: string;
  readonly doneAction: string;
  readonly fallbackAction: string;
  readonly sampleStride: number;
  readonly maxFrames: number;
  readonly maxLongEdgePx: number;
  readonly fpsHint: number;
  readonly args?: Record<string, unknown>;
};
