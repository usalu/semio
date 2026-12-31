/** 🖼️ Tree row thumbnails, the TypeScript twin of `🦀️.rs`: a 16×16 indexed PNG data URL of an RGBA8 image that fits one `UiText`.
 *
 * @see {@link https://www.w3.org/TR/png-3/ PNG} */
export const THUMBNAIL_SIDE = 16;
const SAMPLES = 4;
const ROW = 1 + THUMBNAIL_SIDE / 2;

type Cell = readonly [number, number, number, number];

function fitted(width: number, height: number): readonly [number, number] {
  const long = Math.max(width, height);
  const fit = (side: number) => Math.min(THUMBNAIL_SIDE, Math.max(1, Math.floor((side * THUMBNAIL_SIDE * 2 + long) / (long * 2))));
  return [fit(width), fit(height)];
}

function cellSamples(cell: number, cells: number, extent: number): number[] {
  const start = Math.floor((cell * extent) / cells);
  const span = Math.ceil(((cell + 1) * extent) / cells) - start;
  const count = Math.min(span, SAMPLES);
  return Array.from({ length: count }, (_, index) => start + Math.floor(((2 * index + 1) * span) / (2 * count)));
}

/** 🔬️ Fits the image into the square, centred on transparency, by alpha-weighted averaging. */
export function sampleThumbnailV1(rgba: Uint8Array, width: number, height: number): Cell[] | undefined {
  if (width * height === 0 || rgba.length < width * height * 4) return undefined;
  const [columns, rows] = fitted(width, height);
  const left = (THUMBNAIL_SIDE - columns) >> 1;
  const top = (THUMBNAIL_SIDE - rows) >> 1;
  const cells: Cell[] = Array.from({ length: THUMBNAIL_SIDE ** 2 }, () => [0, 0, 0, 0] as const);
  for (let row = 0; row < rows; row++)
    for (let column = 0; column < columns; column++) {
      const color = [0, 0, 0];
      let alpha = 0;
      let count = 0;
      for (const y of cellSamples(row, rows, height))
        for (const x of cellSamples(column, columns, width)) {
          const at = (y * width + x) * 4;
          for (let channel = 0; channel < 3; channel++) color[channel] += rgba[at + channel]! * rgba[at + 3]!;
          alpha += rgba[at + 3]!;
          count++;
        }
      if (alpha === 0) continue;
      const channel = (index: number) => Math.floor((color[index]! + Math.floor(alpha / 2)) / alpha);
      cells[(top + row) * THUMBNAIL_SIDE + left + column] = [channel(0), channel(1), channel(2), Math.floor((alpha + Math.floor(count / 2)) / count)];
    }
  return cells;
}

function quantize(cells: readonly Cell[]): { palette: Cell[]; indices: number[] } {
  const groups: number[][] = [cells.map((_, at) => at)];
  let unique = 0;
  for (let i = 0; i < cells.length && unique <= 16; i++) {
    let seen = false;
    for (let j = 0; j < i; j++) { const a = cells[i]!, b = cells[j]!; if (a[0] === b[0] && a[1] === b[1] && a[2] === b[2] && a[3] === b[3]) { seen = true; break; } }
    if (!seen) unique++;
  }
  let empty = false, visible = false;
  for (const cell of cells) { if (cell[3] === 0) empty = true; else visible = true; }
  const preserveOccupancy = unique > 16 && empty && visible;
  while (groups.length < 16) {
    let chosen: readonly [number, number] | undefined;
    let most = 0;
    groups.forEach((group, index) => {
      for (let channel = 0; channel < 4; channel++) {
        const values = group.map((at) => cells[at]![channel]!);
        const range = Math.max(...values) - Math.min(...values);
        if (range > most) [most, chosen] = [range, [index, channel]];
      }
    });
    if (preserveOccupancy && groups.length === 1) chosen = [0, 3];
    if (!chosen) break;
    const [index, channel] = chosen;
    const group = [...groups[index]!].sort((a, b) => {
      const [left, right] = [cells[a]!, cells[b]!];
      return left[channel]! - right[channel]! || left[0] - right[0] || left[1] - right[1] || left[2] - right[2] || left[3] - right[3];
    });
    const differs = (at: number) => cells[group[at]!]![channel] !== cells[group[at - 1]!]![channel];
    const middle = group.length >> 1;
    let cut = preserveOccupancy && groups.length === 1 ? group.findIndex(at => cells[at]![3] !== 0) : Math.max(middle, 1);
    if (!(preserveOccupancy && groups.length === 1)) {
      while (cut < group.length && !differs(cut)) cut++;
      if (cut === group.length) for (cut = middle - 1; !differs(cut); cut--);
    }
    groups[index] = group.slice(0, cut);
    groups.push(group.slice(cut));
  }
  const indices = new Array<number>(cells.length).fill(0);
  const palette = groups.map((group, color) => {
    for (const at of group) indices[at] = color;
    const mean = (channel: number) => Math.floor((group.reduce((sum, at) => sum + cells[at]![channel]!, 0) + (group.length >> 1)) / group.length);
    return [mean(0), mean(1), mean(2), mean(3)] as const;
  });
  return { palette, indices };
}

function crc32(bytes: readonly number[]): number {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
  }
  return ~crc >>> 0;
}

function adler32(bytes: readonly number[]): number {
  let low = 1;
  let high = 0;
  for (const byte of bytes) {
    low = (low + byte) % 65521;
    high = (high + low) % 65521;
  }
  return ((high << 16) | low) >>> 0;
}

const word = (value: number): number[] => [(value >>> 24) & 255, (value >>> 16) & 255, (value >>> 8) & 255, value & 255];

function chunk(kind: string, data: readonly number[]): number[] {
  const body = [...Array.from(kind, (letter) => letter.charCodeAt(0)), ...data];
  return [...word(data.length), ...body, ...word(crc32(body))];
}

/** 📦️ Writes the cells as a 4-bit indexed PNG with a stored deflate block, as a data URL. */
export function thumbnailDataUrlV1(cells: readonly Cell[]): string {
  const { palette, indices } = quantize(cells);
  const raw = new Array<number>(ROW * THUMBNAIL_SIDE).fill(0);
  indices.forEach((index, at) => (raw[Math.floor(at / THUMBNAIL_SIDE) * ROW + 1 + ((at % THUMBNAIL_SIDE) >> 1)]! |= index << (at % 2 === 0 ? 4 : 0)));
  const stream = [0x78, 0x01, 0x01, raw.length & 255, raw.length >> 8, ~raw.length & 255, (~raw.length >> 8) & 255, ...raw, ...word(adler32(raw))];
  const png = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
    ...chunk("IHDR", [...word(THUMBNAIL_SIDE), ...word(THUMBNAIL_SIDE), 4, 3, 0, 0, 0]),
    ...chunk("PLTE", palette.flatMap((color) => [color[0], color[1], color[2]])),
    ...chunk("tRNS", palette.map((color) => color[3])),
    ...chunk("IDAT", stream),
    ...chunk("IEND", []),
  ];
  return `data:image/png;base64,${btoa(String.fromCharCode(...png))}`;
}
