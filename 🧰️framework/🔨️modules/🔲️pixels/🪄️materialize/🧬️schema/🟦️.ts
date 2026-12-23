/** 🧬️ The layer value, its intents and witnesses (`🔣️.json`). */
import type { Effect, Retouch, Stroke } from "../../🎛️adjust/🧬️schema/🟦️.ts";
import type { PixelOperation } from "../../✍️editing/🟦️.ts";
import type { MatrixV1, ResampleFilterV1 } from "../../🔁️resample/🧬️schema/🟦️.ts";
import type { TiledImageRefV1 } from "../../🧱️tiles/🧬️schema/🟦️.ts";

export type SpanV1 = Readonly<{ start: number; length: number; coverage: number }>;
export type SelectionV1 = Readonly<{ spans: readonly SpanV1[] }> | Readonly<{ mask: TiledImageRefV1 }>;
export type RunV1 = Readonly<{ start: number; length: number }>;
export type PixelWriteV1 = Readonly<{ x: number; y: number; width: number; height: number; runs: readonly RunV1[]; samples: readonly number[] }>;
type Sized = Readonly<{ width: number; height: number; filter: ResampleFilterV1 }>;
export type ActionV1 =
  | Readonly<{ operation: PixelOperation }>
  | Readonly<{ x: number; y: number; tolerance: number; operation: PixelOperation }>
  | Readonly<{ resize: Sized }>
  | Readonly<{ transform: Sized & Readonly<{ matrix: MatrixV1 }> }>
  | Readonly<{ transformSelection: Sized & Readonly<{ x: number; y: number; matrix: MatrixV1 }> }>
  | Readonly<{ effect: Effect }>
  | Readonly<{ retouch: Retouch; stroke: Stroke }>
  | Readonly<{ strokePart: Readonly<{ operation: PixelOperation; original: LayerImageV1 }> }>
  | Readonly<{ normaliseMask: true }>
  | Readonly<{ maskGradient: Effect }>
  | Readonly<{ write: PixelWriteV1 }>;
export type IntentV1 = ActionV1 & Readonly<{ selection?: SelectionV1 }>;
export type WitnessV1 = Readonly<{ input: string; result: TiledImageRefV1 }>;
export type LayerImageV1 = Readonly<{ stored: TiledImageRefV1 }> | Readonly<{ id: string; width: number; height: number; input: LayerImageV1; intent: IntentV1; witness?: WitnessV1 }>;
export const MINIMUM_CACHE_BYTES = 2 * 1024 * 1024;
export const MAXIMUM_INLINE_SPANS = 512;
export const PAINT_CHUNK_POINTS = 2048;
export const MAXIMUM_PAINT_POINTS = 131072;
export const MAXIMUM_WRITE_SAMPLE_BYTES = 65536;
