/** 🧊️ Twin of `🦀️.rs`: `.cube` tables and their tetrahedral interpolation in exact integers. */

export const MAXIMUM_CUBE_SIZE = 65;
export type Cube = { size: number; table: Uint8Array };

/** 📖️ Reads a `.cube` text with a unit domain. */
export function parseCube(text: string): Cube {
  const fail = (what: string): never => { throw new RangeError(what); };
  const number = (word: string | undefined) => (word !== undefined && /^[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?$/.test(word) ? Number(word) : fail("A cube row holds three numbers"));
  let size = 0;
  const values: number[] = [];
  for (const raw of text.replace(/^\uFEFF/, "").split("\n")) {
    const line = raw.trim();
    if (!line || line.startsWith("#") || line.startsWith("TITLE")) continue;
    const words = line.split(/\s+/);
    if (words[0] === "LUT_3D_SIZE") {
      if (size) fail("The cube states its size twice");
      size = Number(words[1]);
      if (!Number.isInteger(size) || size < 2 || size > MAXIMUM_CUBE_SIZE) fail("The cube size must be 2 to 65");
    } else if (words[0] === "DOMAIN_MIN" || words[0] === "DOMAIN_MAX") {
      const unit = words[0] === "DOMAIN_MIN" ? 0 : 1;
      if (words.length !== 4 || words.slice(1).some((word) => Number(word) !== unit)) fail("Only the unit domain is supported");
    } else if (words[0] === "LUT_3D_INPUT_RANGE") {
      if (words.length !== 3 || Number(words[1]) !== 0 || Number(words[2]) !== 1) fail("Only the unit domain is supported");
    } else {
      if (words.length !== 3 || values.length >= size ** 3 * 3) fail("A cube row holds three numbers");
      for (const word of words) values.push(Math.round(Math.min(1, Math.max(0, number(word))) * 255));
    }
  }
  if (!size || values.length !== size ** 3 * 3) fail("The cube is incomplete");
  return { size, table: Uint8Array.from(values) };
}

/** 🔺️ The colour a cube gives, weighted over the four corners of its tetrahedron. */
export function lookupCube({ size, table }: Cube, color: readonly [number, number, number]): [number, number, number] {
  const steps = [1, size, size * size];
  let base = 0;
  const fraction = color.map((value, axis) => {
    const position = value * (size - 1);
    const cell = Math.min(Math.floor(position / 255), size - 2);
    base += cell * steps[axis]!;
    return [position - cell * 255, steps[axis]!] as const;
  }).sort((left, right) => right[0] - left[0]);
  const [[high, first], [middle, second], [low, third]] = fraction as [readonly [number, number], readonly [number, number], readonly [number, number]];
  const corners = [base, base + first, base + first + second, base + first + second + third];
  const weights = [255 - high, high - middle, middle - low, low];
  return [0, 1, 2].map((c) => Math.floor((corners.reduce((sum, corner, i) => sum + table[corner * 3 + c]! * weights[i]!, 0) + 127) / 255)) as [number, number, number];
}
