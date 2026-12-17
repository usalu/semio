import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluateDrawing } from "../../../../🔨️modules/🧮️evaluation/🟦️.ts";
import { simplify } from "../../../../🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { PLANAR_VIEWPOINTS, type Asset, type Manifest } from "../../../../🧬️schema/🟦️.ts";
import { APP_CONFIG, categoryPicks, previewLayout, type PreviewSpan } from "../../../../🎯️targets/⚛️react/🔨️modules/⚙️config/🟦️.ts";

/** 🏞️ Draw clip zero at the same scale and world origin as the interactive preview. */
export function overviewStills(root: string): string {
  const manifest: Manifest = JSON.parse(readFileSync(join(root, "🔣️.json"), "utf8"));
  const featured = manifest.collections.find((collection) => collection.id === APP_CONFIG.featuredCollection)!.assets;
  const paths: string[] = [];
  const spans = new Map<string, PreviewSpan>();
  const measure = (id: string): PreviewSpan => {
    const cached = spans.get(id);
    if (cached) return cached;
    const entry = manifest.entries.find((candidate) => candidate.id === id)!;
    const category = manifest.categories.find((candidate) => candidate.id === entry.category)!;
    const { asset } = JSON.parse(readFileSync(join(root, category.folder, id, "🔣️.json"), "utf8")) as { asset: Asset };
    const clip = asset.clips.find((candidate) => candidate.id === asset.presentation.defaultClip)!;
    const state = evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS: 0 }, { kind: "scale", scale: { denominator: 100 } });
    const unit = 128 / Math.max(asset.dimensions.heightM, 0.1);
    for (const view of PLANAR_VIEWPOINTS) {
      const contours = [[], []] as string[][];
      for (const { shape, rings, closed } of state.shapes[view]) {
        if (shape.role === "ground") continue;
        for (const ring of rings) {
          const points = simplify(ring, closed, 0.85 / unit).map(({ x, y }) => Math.round(x * unit) + " " + Math.round(-y * unit));
          if (points.length > 1) contours[closed ? 0 : 1].push("M" + points.join(" ") + (closed ? "Z" : ""));
        }
      }
      const pathsOf = contours.map((lines, index) => lines.length ? `<path d="${lines.join("")}" fill="${index ? "none" : "var(--base,none)"}" vector-effect="non-scaling-stroke"/>` : "");
      paths.push(`<g id="staffage-ink-${view}-${id}" transform="scale(${1 / unit})" stroke="currentColor" stroke-width="0.8" stroke-linejoin="round">${pathsOf.join("")}</g>`);
    }
    const width = Math.max(0.1, state.bounds.maxX - state.bounds.minX);
    const lane = clip.rootMotion === "plant" && clip.advanceM !== undefined ? Math.max(clip.advanceM * 2, width) : null;
    const span = { id, width, lane, height: asset.dimensions.heightM, minX: state.bounds.minX, root: state.bones[asset.rig.root]?.origin.x ?? 0 };
    spans.set(id, span);
    return span;
  };
  const symbol = (id: string, ids: readonly string[]): string => {
    const figures = ids.map(measure).map((span) => id === "hero" ? span : { ...span, lane: null });
    const { items, totalM, tallestM } = previewLayout(figures);
    const ink = items.map((item) => `<use href="#staffage-ink-elevation-${item.id}" x="${item.x + (item.lane === null ? -item.root : item.phase)}"/>`).join("");
    return `<symbol id="staffage-still-${id}" data-spans='${JSON.stringify(figures)}' viewBox="-0.05 ${-tallestM * 1.08} ${totalM + 0.1} ${tallestM * 1.08 + 0.05}">${ink}</symbol>`;
  };
  const symbols = manifest.categories.flatMap(({ id }) => [true, false].map((compact) => symbol(compact ? id : id + "-wide", categoryPicks(manifest.entries, id, compact).map((entry) => entry.id))));
  symbols.push(symbol("hero", featured));
  return `<svg aria-hidden="true" width="0" height="0" style="position:absolute"><defs>${paths.join("")}${symbols.join("")}</defs></svg>`;
}
