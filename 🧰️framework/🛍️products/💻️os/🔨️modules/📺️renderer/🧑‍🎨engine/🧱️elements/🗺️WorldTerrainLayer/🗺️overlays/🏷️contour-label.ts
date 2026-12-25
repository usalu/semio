/** 🔤️ A contour line's elevation in metres with the decimal mark of `locale`; an unknown locale reads every language. */
export function terrainContourLabelText(elevation: number, locale: string): string {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  const languages = primary === "en" || primary === "de" ? [primary] : ["en", "de"];
  const value = Math.round(elevation * 1000) / 1000 + 0;
  return [...new Set(languages.map((language) => `${new Intl.NumberFormat(language, { useGrouping: false, maximumFractionDigits: 3 }).format(value)} m`))].join(" / ");
}

/** 📦️ A label competing for screen space: its line's length and its `[left, top, width, height]` in pixels. */
export type TerrainContourLabelCandidate = { readonly id: string; readonly length: number; readonly rect: readonly [number, number, number, number] };

const OCCLUSION_TOLERANCE = 0.002;

/** 🙈️ Whether the terrain hit of the ray from `origin` towards `anchor` lies clearly in front of the anchor. */
export function terrainContourLabelOccluded(origin: readonly number[], anchor: readonly number[], hit: readonly number[] | null | undefined): boolean {
  const distance = (point: readonly number[]) => Math.hypot(point[0]! - origin[0]!, point[1]! - origin[1]!, point[2]! - origin[2]!);
  return !!hit && distance(hit) < distance(anchor) * (1 - OCCLUSION_TOLERANCE);
}

/** 🧹️ Indices of the labels that stay: longer lines first, then id, left and top; a label overlapping a kept one is dropped. */
export function declutterTerrainContourLabels(candidates: readonly TerrainContourLabelCandidate[]): number[] {
  const compare = (a: TerrainContourLabelCandidate, b: TerrainContourLabelCandidate) => b.length - a.length || (a.id < b.id ? -1 : Number(a.id > b.id)) || a.rect[0] - b.rect[0] || a.rect[1] - b.rect[1];
  const overlaps = ([ax, ay, aw, ah]: TerrainContourLabelCandidate["rect"], [bx, by, bw, bh]: TerrainContourLabelCandidate["rect"]) => ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah;
  const kept: number[] = [];
  for (const index of candidates.map((_, index) => index).sort((a, b) => compare(candidates[a]!, candidates[b]!))) {
    if (!kept.some((other) => overlaps(candidates[other]!.rect, candidates[index]!.rect))) kept.push(index);
  }
  return kept.sort((a, b) => a - b);
}
