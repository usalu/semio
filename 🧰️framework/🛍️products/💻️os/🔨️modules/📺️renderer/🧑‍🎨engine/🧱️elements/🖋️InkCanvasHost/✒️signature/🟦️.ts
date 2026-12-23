/** ✒️ The domain-neutral ink signature model: the scene document, pointer stroke normalization and simplification, the bounds, the typed-name strokes and the SVG path.
 *
 * @see ../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧬️schema/✒️ink-signature/🔣️.json
 */

export type InkSignatureValue = { readonly width: number; readonly height: number; readonly strokes: readonly (readonly number[])[] };
export type InkSignatureCommit = { readonly controllerId: string; readonly action: string; readonly argument: string; readonly arguments: Readonly<Record<string, string>> };
export type InkSignatureDocument = {
  readonly schema: "ink.signature";
  readonly label: string;
  readonly locale: "en" | "de";
  readonly disabled: boolean;
  readonly reduced: boolean;
  readonly value: InkSignatureValue | null;
  readonly commit?: InkSignatureCommit;
};
export type InkSignatureLimit = "strokes" | "points" | "size";

export const INK_SIGNATURE_LIMITS = { width: 600, height: 200, maxStrokes: 512, maxPoints: 20000, maxBytes: 16000, maxStrokePoints: 300, maxNameLength: 60, tolerance: 1.2 } as const;

export function parseInkSignature(documentJson: string | undefined): InkSignatureDocument | null {
  try {
    const parsed = JSON.parse(documentJson ?? "") as Partial<InkSignatureDocument>;
    return parsed.schema === "ink.signature" ? (parsed as InkSignatureDocument) : null;
  } catch {
    return null;
  }
}

/** 🪡️ Ramer–Douglas–Peucker over a flat `x,y` list, iterative so that a long stroke cannot exhaust the stack. */
export function simplifyInkStroke(stroke: readonly number[], tolerance: number): number[] {
  const count = stroke.length / 2;
  if (count <= 2) return [...stroke];
  const kept = new Array<boolean>(count).fill(false);
  kept[0] = kept[count - 1] = true;
  const spans: [number, number][] = [[0, count - 1]];
  while (spans.length) {
    const [from, to] = spans.pop()!;
    const ax = stroke[2 * from]!, ay = stroke[2 * from + 1]!, dx = stroke[2 * to]! - ax, dy = stroke[2 * to + 1]! - ay, length = dx * dx + dy * dy;
    let farthest = -1, reach = tolerance;
    for (let index = from + 1; index < to; index += 1) {
      const px = stroke[2 * index]! - ax, py = stroke[2 * index + 1]! - ay;
      const t = length === 0 ? 0 : Math.max(0, Math.min(1, (px * dx + py * dy) / length));
      const distance = Math.hypot(px - t * dx, py - t * dy);
      if (distance > reach) [farthest, reach] = [index, distance];
    }
    if (farthest < 0) continue;
    kept[farthest] = true;
    spans.push([from, farthest], [farthest, to]);
  }
  return kept.flatMap((keep, index) => (keep ? [stroke[2 * index]!, stroke[2 * index + 1]!] : []));
}

export function normalizeInkStroke(samples: readonly (readonly [number, number])[], width: number, height: number): number[] {
  const points: number[] = [];
  for (const [x, y] of samples) {
    const px = Math.min(width, Math.max(0, Math.round(x))), py = Math.min(height, Math.max(0, Math.round(y)));
    if (points[points.length - 2] !== px || points[points.length - 1] !== py) points.push(px, py);
  }
  let tolerance: number = INK_SIGNATURE_LIMITS.tolerance, simple = simplifyInkStroke(points, tolerance);
  while (simple.length / 2 > INK_SIGNATURE_LIMITS.maxStrokePoints) simple = simplifyInkStroke(points, (tolerance *= 2));
  return simple;
}

export function appendInkStroke(value: InkSignatureValue | null, stroke: readonly number[]): { readonly value: InkSignatureValue } | { readonly limit: InkSignatureLimit } {
  const next = { width: value?.width ?? INK_SIGNATURE_LIMITS.width, height: value?.height ?? INK_SIGNATURE_LIMITS.height, strokes: [...(value?.strokes ?? []), stroke] };
  if (next.strokes.length > INK_SIGNATURE_LIMITS.maxStrokes) return { limit: "strokes" };
  if (next.strokes.reduce((sum, item) => sum + item.length / 2, 0) > INK_SIGNATURE_LIMITS.maxPoints) return { limit: "points" };
  if (JSON.stringify(next).length > INK_SIGNATURE_LIMITS.maxBytes) return { limit: "size" };
  return { value: next };
}

export function undoInkStroke(value: InkSignatureValue | null): InkSignatureValue | null {
  return value && value.strokes.length > 1 ? { ...value, strokes: value.strokes.slice(0, -1) } : null;
}

export function inkStrokePath(stroke: readonly number[]): string {
  let path = `M${stroke[0]},${stroke[1]}`;
  for (let index = stroke.length > 2 ? 2 : 0; index < stroke.length; index += 2) path += `L${stroke[index]},${stroke[index + 1]}`;
  return path;
}

//#region 🔖️TypedName
const GLYPHS: Readonly<Record<string, string>> = {
  A: "062046;1434", B: "0600303142330344453606", C: "4130101105163645", D: "06002041453606", E: "40000646;0333", F: "400006;0333", G: "41301001051636454323", H: "0006;4046;0343", I: "1030;2026;1636", J: "4045361605",
  K: "0006;400346", L: "000646", M: "0600234046", N: "06004640", O: "100105163645413010", P: "06003041423303", Q: "100105163645413010;2446", R: "06003041423303;2346", S: "413010010213334445361605", T: "0040;2026",
  U: "000516364540", V: "002640", W: "0016233640", X: "0046;4006", Y: "002340;2326", Z: "00400646",
  "0": "100105163645413010;1531", "1": "112026;1636", "2": "01103041420646", "3": "01103041423313;334445361605", "4": "36300444", "5": "400002324345361605", "6": "3010010516364544331304", "7": "004016",
  "8": "13020110304142331304051636454433", "9": "4233130201103041453616", "-": "1333", "'": "2021", "’": "2021", ".": "2526", ",": "2617", "(": "3021111526 36", ")": "1021313526 16", "&": "46131120312205163644", "/": "0640", "+": "2125;0343",
};
const DIACRITICS: Readonly<Record<string, string>> = { "\u0308": "1h1h;3h3h", "\u0301": "2i3g", "\u0300": "1g2i", "\u0302": "1i2g3i", "\u0303": "0i1g3i4g", "\u030a": "2g3h2i1h2g", "\u030c": "1g2i3g", "\u0327": "2627" };
const DIGITS = "0123456789ghi";
const RAISED: Readonly<Record<string, number>> = { g: -2, h: -1.4, i: -0.8 };

const polylines = (glyph: string) => glyph.replace(/ /g, "").split(";").map((line) => Array.from({ length: line.length / 2 }, (_, index) => [Number(line[2 * index]), RAISED[line[2 * index + 1]!] ?? DIGITS.indexOf(line[2 * index + 1]!)] as const));

/** ⌨️ The keyboard alternative: a typed name drawn with an owned single-line stroke alphabet, lower case as small capitals. */
export function typedInkSignature(name: string, width: number, height: number): { readonly value: InkSignatureValue | null; readonly unsupported: readonly string[] } {
  const unsupported = new Set<string>(), strokes: (readonly (readonly [number, number])[])[] = [];
  let advance = 0;
  for (const letter of [...name.trim().normalize("NFC")].slice(0, INK_SIGNATURE_LIMITS.maxNameLength)) {
    if (/\s/u.test(letter)) { advance += 4; continue; }
    const [plain = "", ...marks] = [...(letter === "ß" || letter === "ẞ" ? "B" : letter).normalize("NFD")];
    const upper = plain.toUpperCase(), glyph = GLYPHS[upper];
    if (glyph === undefined || marks.some((mark) => DIACRITICS[mark] === undefined)) { unsupported.add(letter); continue; }
    const size = plain !== upper && letter !== "ß" ? 0.7 : 1;
    for (const line of [...polylines(glyph), ...marks.flatMap((mark) => polylines(DIACRITICS[mark]!))]) strokes.push(line.map(([x, y]) => [advance + x * size, 6 - (6 - y) * size] as const));
    advance += 4 * size + 2;
  }
  if (unsupported.size || strokes.length === 0) return { value: null, unsupported: [...unsupported] };
  const units = advance - 2, scale = Math.min(height / 12, (width - height / 5) / units), left = (width - units * scale) / 2, baseline = height * 0.75;
  return { value: { width, height, strokes: strokes.map((line) => line.flatMap(([x, y]) => [Math.round(left + x * scale), Math.round(baseline - (6 - y) * scale)])) }, unsupported: [] };
}
//#endregion 🔖️TypedName
