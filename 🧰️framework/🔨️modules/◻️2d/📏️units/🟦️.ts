/** 📏️ The length units a user reads and types: one factor table in CSS pixels (96 per inch), display text per locale and the typed arithmetic of numeric fields. Twin of `🦀️.rs`. */

export const UNITS = [["px", 1], ["mm", 96 / 25.4], ["cm", 96 / 2.54], ["in", 96], ["pt", 96 / 72], ["pc", 16]] as const;
export type LengthUnit = (typeof UNITS)[number][0];
const DECIMALS = [2, 2, 3, 4, 2, 3] as const;
export const SHOWN_MAXIMUM = 1e9;

/** ⚖️ CSS pixels per `unit`. */
export function unitFactor(unit: string): number | null {
  return UNITS.find(([name]) => name === unit)?.[1] ?? null;
}

/** 🔢️ `value` with at most `decimals` places, halves away from zero, no trailing zeros, the decimal comma for `de`; `null` above {@link SHOWN_MAXIMUM}. */
export function formatNumber(value: number, decimals: number, locale: string): string | null {
  if (!Number.isFinite(value) || Math.abs(value) > SHOWN_MAXIMUM || decimals > 6) return null;
  const power = 10 ** decimals, scaled = Math.floor(Math.abs(value) * power + 0.5);
  const sign = value < 0 && scaled !== 0 ? "-" : "";
  const fraction = scaled % power === 0 ? "" : `${locale === "de" ? "," : "."}${String(scaled % power).padStart(decimals, "0").replace(/0+$/, "")}`;
  return `${sign}${Math.floor(scaled / power)}${fraction}`;
}

/** 🏷️ The display text of a length of `pixels` in `unit`, such as `10,5 mm`. */
export function formatLength(pixels: number, unit: string, locale: string): string | null {
  const index = UNITS.findIndex(([name]) => name === unit);
  if (index < 0) return null;
  const number = formatNumber(pixels / UNITS[index]![1], DECIMALS[index]!, locale);
  return number === null ? null : `${number} ${unit}`;
}

/** 🧮️ The value `source` asks for; see the Rust twin for the grammar. */
export function evaluate(source: string, current: number, unit: string | null): number | null {
  const text = source.trim();
  if (text.length === 0 || text.length > 64 || !/^[\x00-\x7f]+$/.test(text)) return null;
  const factor = unit === null ? null : unitFactor(unit);
  if (unit !== null && factor === null) return null;
  const scale = factor ?? 1, present = current / scale;
  let at = 0;
  const peek = (): string => {
    while (/\s/.test(text[at] ?? "")) at += 1;
    return text[at] ?? "";
  };
  const take = (expected: string): string | null => {
    const next = peek();
    if (next === "" || !expected.includes(next)) return null;
    at += 1;
    return next;
  };
  const atom = (): number | null => {
    if (take("-")) { const value = atom(); return value === null ? null : -value; }
    if (take("(")) { const value = sum(null); return value !== null && take(")") ? value : null; }
    peek();
    const digits = /^[0-9.,]*/.exec(text.slice(at))![0];
    at += digits.length;
    const normal = digits.replaceAll(",", ".");
    if (!/^(\d+\.?\d*|\.\d+)$/.test(normal)) return null;
    const number = Number(normal);
    if (take("%")) return (number / 100) * present;
    peek();
    const named = UNITS.find(([name]) => text.startsWith(name, at));
    if (!named) return number;
    if (factor === null) return null;
    at += named[0].length;
    return (number * named[1]) / factor;
  };
  const product = (first: number | null): number | null => {
    let value = first ?? atom();
    for (let operator = value === null ? null : take("*/"); operator; operator = take("*/")) {
      const next = atom();
      if (next === null || value === null) return null;
      value = operator === "*" ? value * next : value / next;
    }
    return value;
  };
  const sum = (first: number | null): number | null => {
    let value = product(first);
    for (let operator = value === null ? null : take("+-"); operator; operator = take("+-")) {
      const next = product(null);
      if (next === null || value === null) return null;
      value += operator === "+" ? next : -next;
    }
    return value;
  };
  let value: number | null;
  if (text.startsWith("+")) {
    at = 1;
    const added = sum(null);
    value = added === null ? null : present + added;
  } else value = sum(text.startsWith("*") || text.startsWith("/") ? present : null);
  if (value === null || peek() !== "" || !Number.isFinite(value * scale)) return null;
  return value * scale;
}

/** 🔁️ The pixels a field commits. The round trip rule: text left as it was shown keeps the stored value exactly, so rounding for display never changes a document. */
export function commitLength(source: string, current: number, unit: string, locale: string): number | null {
  return formatLength(current, unit, locale) === source.trim() ? current : evaluate(source, current, unit);
}
