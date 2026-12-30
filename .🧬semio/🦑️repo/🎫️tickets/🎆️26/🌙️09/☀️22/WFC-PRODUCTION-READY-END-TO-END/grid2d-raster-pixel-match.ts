/** 🎨️ Locate the complete neutral RGBA tile inside a composited Canvas2D screenshot. */
export type Fixture = { width: number; height: number; palette: number[][]; rows: string[] };
export type RasterMatch = { x: number; y: number; pitch: number; background: readonly number[] };

export function findRaster(raw: Uint8Array, width: number, height: number, fixture: Fixture, backgrounds: readonly (readonly number[])[], tolerance = 14): RasterMatch | null {
  if (fixture.width !== 9 || fixture.height !== 9 || fixture.rows.length !== 9 || raw.length !== width * height * 4) throw Error('Unexpected image or neutral fixture dimensions');
  const colour = (x: number, y: number) => { const i = (y * width + x) * 4; return [raw[i]!, raw[i + 1]!, raw[i + 2]!]; };
  const near = (x: number, y: number, index: number, bg: readonly number[]) => {
    if (x < 0 || y < 0 || x >= width || y >= height) return false;
    const rgba = fixture.palette[index]; if (!rgba || rgba.length !== 4) return false;
    const a = rgba[3]! / 255, pixel = colour(x, y);
    return pixel.every((value, channel) => Math.abs(value - Math.round(rgba[channel]! * a + bg[channel]! * (1 - a))) <= tolerance);
  };
  const first = Number(fixture.rows[0]![0]);
  for (let y = 0; y < height; y += 2) for (let x = 0; x < width; x += 2) {
    if (!near(x, y, first, backgrounds[0]!)) continue;
    for (let pitch = 3; pitch <= Math.min(64, Math.floor((width - x - 1) / 8), Math.floor((height - y - 1) / 8)); pitch++) {
      for (const bg of backgrounds) {
        if (!near(x + pitch, y, Number(fixture.rows[0]![1]), bg) || !near(x + 2 * pitch, y, Number(fixture.rows[0]![2]), bg) || !near(x + 3 * pitch, y, Number(fixture.rows[0]![3]), bg)) continue;
        let ok = true;
        for (let row = 0; row < 9 && ok; row++) for (let col = 0; col < 9; col++) if (!near(x + col * pitch, y + row * pitch, Number(fixture.rows[row]![col]), bg)) { ok = false; break; }
        if (ok) return { x, y, pitch, background: bg };
      }
    }
  }
  return null;
}
