import type { DrawingGuideAxis } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";

/** ➕️ `create-guide` payload. */
export interface CreateGuide {
  readonly guideId: string;
  readonly axis: DrawingGuideAxis;
  readonly position: number;
  readonly locked: boolean;
}
