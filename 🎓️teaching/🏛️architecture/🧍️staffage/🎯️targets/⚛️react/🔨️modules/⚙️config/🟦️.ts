import type { CategoryId, ManifestEntry } from "../../../../🧬️schema/🟦️.ts";

/** ⚙️ Editorial choices of the app that are not code: which manifest collection the hero frieze shows.
 * @see ../../../../🗂️catalog/🔣️.json — the collections
 */
export const APP_CONFIG = { featuredCollection: "street-life" } as const;

/** 🗂️ The still and animated previews share the same selection of representative figures. */
export function categoryPicks(entries: readonly ManifestEntry[], category: CategoryId, compact: boolean): ManifestEntry[] {
  const authored = entries.filter((entry) => entry.category === category && entry.completion !== "planned");
  const heights = authored.map((entry) => entry.heightM).sort((a, b) => a - b);
  const cap = Math.max(4, 2.5 * (heights[Math.floor(heights.length / 2)] ?? 0));
  return authored.filter((entry) => entry.heightM <= cap).slice(0, compact ? 2 : 4);
}

/** 📐 Measurements in metres of a preview at the start of its clip. */
export type PreviewSpan = { readonly id: string; readonly minX: number; readonly width: number; readonly height: number; readonly lane: number | null; readonly root: number };

/** 🧍 Keep every reading position fixed while neighbouring figures load. */
export function previewLayout(spans: readonly PreviewSpan[]) {
  let cursor = 0;
  const items = spans.map((span) => {
    const phase = span.lane === null ? 0 : Math.min(span.lane / 2, 0.5);
    const x = cursor - span.minX + (span.lane === null ? span.root : 0);
    cursor += (span.lane ?? span.width) + 0.7;
    return { ...span, x, phase };
  });
  return { items, totalM: Math.max(0.5, cursor - 0.7), tallestM: Math.max(1, ...spans.map((span) => span.height)) };
}
