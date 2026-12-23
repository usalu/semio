/** 🔤️ One field value; a color is the text `#rrggbbaa`. */
export type CardValue = string | number | boolean;
export type CardContent = Readonly<Record<string, CardValue>>;
export type CardLabel = Readonly<{ en: string; de: string }>;
export type CardFieldKind =
  | Readonly<{ type: "text"; multiline: boolean; maximumBytes: number }>
  | Readonly<{ type: "number"; minimum: number; maximum: number; step: number }>
  | Readonly<{ type: "flag" }>
  | Readonly<{ type: "color" }>
  | Readonly<{ type: "choice"; options: readonly Readonly<{ value: string; label: CardLabel }>[] }>;
export type CardField = Readonly<{ key: string; label: CardLabel; kind: CardFieldKind; default: CardValue }>;
/** 📐️ `[a, b, c, d, e, f]` as in SVG `matrix()`. */
export type CardAffine = readonly [number, number, number, number, number, number];

/** ⚠️ Why a content text was refused. */
export class CardContentError extends Error {
  constructor(readonly reason: "syntax" | "duplicate") {
    super(`card content: ${reason}`);
  }
}

const space = /[ \n\r\t]*/y;
const text = /"(?:[^"\\\u0000-\u001f]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*"/y;
const scalar = /true|false|-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/y;

/** 📥️ Reads a flat JSON object and refuses nesting, null, duplicates and lone surrogates. */
export function parseCardContent(source: string): CardContent {
  const fields = new Map<string, CardValue>();
  let at = 0;
  const take = (pattern: RegExp): string | undefined => {
    pattern.lastIndex = at;
    const found = pattern.exec(source)?.[0];
    at += found?.length ?? 0;
    return found;
  };
  const mark = (character: string): boolean => {
    take(space);
    const found = source[at] === character;
    at += Number(found);
    return found;
  };
  const need = <T>(value: T | undefined | false): T => {
    if (value === undefined || value === false) throw new CardContentError("syntax");
    return value;
  };
  const string = (): string => {
    take(space);
    const value = JSON.parse(need(take(text))) as string;
    need(value.isWellFormed());
    return value;
  };
  if (source === "") return {};
  need(mark("{"));
  if (!mark("}")) {
    do {
      const key = string();
      need(mark(":"));
      take(space);
      const value: CardValue = source[at] === '"' ? string() : JSON.parse(need(take(scalar)));
      need(typeof value !== "number" || Number.isFinite(value));
      if (fields.has(key)) throw new CardContentError("duplicate");
      fields.set(key, value);
    } while (mark(","));
    need(mark("}"));
  }
  take(space);
  need(at === source.length);
  return Object.fromEntries(fields);
}

/** 📤️ Writes the canonical text: keys in code point order, plain decimals, minimal escapes. */
export function canonicalCardContent(content: CardContent): string {
  const points = (key: string): number[] => Array.from(key, (character) => character.codePointAt(0)!);
  const order = (left: string, right: string): number => {
    const [a, b] = [points(left), points(right)];
    const index = a.findIndex((point, place) => point !== b[place]);
    return index < 0 ? a.length - b.length : a[index]! - (b[index] ?? -1);
  };
  const value = (item: CardValue): string => (typeof item === "number" ? decimal(item) : JSON.stringify(item));
  return `{${Object.keys(content).sort(order).map((key) => `${JSON.stringify(key)}:${value(content[key]!)}`).join(",")}}`;
}

/** ✅️ Whether `field` can hold `value`. */
export function admitsCardValue(field: CardField, value: CardValue): boolean {
  const { kind } = field;
  switch (kind.type) {
    case "text":
      return typeof value === "string" && new TextEncoder().encode(value).length <= kind.maximumBytes && (kind.multiline || !value.includes("\n"));
    case "number":
      return typeof value === "number" && value >= kind.minimum && value <= kind.maximum;
    case "flag":
      return typeof value === "boolean";
    case "color":
      return typeof value === "string" && /^#[0-9a-fA-F]{8}$/.test(value);
    case "choice":
      return kind.options.some((option) => option.value === value);
  }
}

/** 🧭️ Places a drawing of `size` into frame bounds turned by `rotation` radians about their centre. */
export function cardPlacement(size: readonly [number, number], x: number, y: number, width: number, height: number, rotation: number): CardAffine {
  const scale = [size[0] > 0 ? width / size[0] : 1, size[1] > 0 ? height / size[1] : 1] as const;
  const [sin, cos] = [Math.sin(rotation), Math.cos(rotation)];
  const [halfWidth, halfHeight] = [width / 2, height / 2];
  return [cos * scale[0], sin * scale[0], -sin * scale[1], cos * scale[1], x + halfWidth - halfWidth * cos + halfHeight * sin, y + halfHeight - halfWidth * sin - halfHeight * cos];
}

function decimal(value: number): string {
  const plain = String(value === 0 ? 0 : value);
  const [mantissa, exponent] = plain.split("e");
  if (exponent === undefined) return plain;
  const sign = mantissa!.startsWith("-") ? "-" : "";
  const [whole, fraction = ""] = mantissa!.replace("-", "").split(".");
  const [digits, point] = [whole! + fraction, whole!.length + Number(exponent)];
  return point <= 0 ? `${sign}0.${"0".repeat(-point)}${digits}` : `${sign}${digits.padEnd(point, "0")}`;
}
