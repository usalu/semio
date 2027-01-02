const diamond = Array.from({ length: 9 }, (_, i) => i - 4).flatMap(dy => {
  const dx = 4 - Math.abs(dy);
  return dx ? [[-dx, dy], [dx, dy]] : [[0, dy]];
});
const interior = [[-1, 0], [1, 0], [0, -1], [0, 1]];
const exterior = [[-7, 0], [7, 0], [0, -7], [0, 7], [-4, -4], [-4, 4], [4, -4], [4, 4]];

/** 🔷 Finds an isolated painted stock-heading diamond in a small viewport raster. */
export function locateHeading({ width, height, rgba }) {
  const candidates = [];
  for (let y = 7; y < height - 7; y++) for (let x = 7; x < width - 7; x++) {
    const origin = (y * width + x) * 4;
    const contrast = ([dx, dy]) => {
      const at = ((y + dy) * width + x + dx) * 4;
      const alpha = rgba[at + 3] / 255, baseline = rgba[origin + 3] / 255;
      return Math.max(...[0, 1, 2].map(channel =>
        Math.abs(alpha * (rgba[at + channel] - 128) - baseline * (rgba[origin + channel] - 128))));
    };
    const ring = diamond.filter(([dx, dy]) => {
      const xStep = Math.sign(dx), yStep = Math.sign(dy);
      return Math.max(contrast([dx, dy]), contrast([dx - xStep, dy - yStep]),
        contrast([dx + xStep, dy]), contrast([dx, dy + yStep])) >= 25;
    }).length;
    if (ring < 14 || interior.some(point => contrast(point) >= 32)) continue;
    const noise = exterior.filter(point => contrast(point) >= 32).length;
    if (noise < 3) candidates.push({ x, y, score: ring - noise });
  }
  candidates.sort((a, b) => b.score - a.score);
  const best = candidates[0];
  if (!best || candidates.some(hit => Math.abs(hit.x - best.x) > 4 || Math.abs(hit.y - best.y) > 4)) return null;
  return { x: candidates.reduce((sum, hit) => sum + hit.x, 0) / candidates.length, y: candidates.reduce((sum, hit) => sum + hit.y, 0) / candidates.length, score: best.score };
}
