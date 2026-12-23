/** 🖼️ The stored images an operation names, as an envelope carries them: the TypeScript twin of the Rust `ImageReference`.
 * @see ./🦀️.rs */

/** 🧱️ Longest reference line of one envelope. */
export const ENVELOPE_REFERENCES_MAXIMUM_BYTES = 8_192;

/** 🖼️ One stored image an operation names: the extent and the root address of its tile tree, as 64 hex digits. */
export type ImageReference = Readonly<{ root: string; width: number; height: number }>;

const ONE = /^([0-9a-f]{64}):([1-9][0-9]{0,9})x([1-9][0-9]{0,9})$/;

const order = (left: ImageReference, right: ImageReference): number => (left.root !== right.root ? (left.root < right.root ? -1 : 1) : left.width !== right.width ? left.width - right.width : left.height - right.height);

/** ✍️ The canonical line of `references`, sorted and without repeats; `null` for none. */
export function imageReferenceLine(references: readonly ImageReference[]): string | null {
  const sorted = [...references].sort(order).filter((reference, at, all) => at === 0 || order(all[at - 1]!, reference) !== 0);
  return sorted.length === 0 ? null : sorted.map((reference) => `${reference.root}:${reference.width}x${reference.height}`).join(",");
}

/** 👁️ The references of a canonical line; `null` when the line is not canonical or too long. */
export function parseImageReferenceLine(line: string): readonly ImageReference[] | null {
  if (line.length > ENVELOPE_REFERENCES_MAXIMUM_BYTES) return null;
  const references: ImageReference[] = [];
  for (const text of line.split(",")) {
    const match = ONE.exec(text);
    if (match === null || Number(match[2]) > 0xffff_ffff || Number(match[3]) > 0xffff_ffff) return null;
    references.push({ root: match[1]!, width: Number(match[2]), height: Number(match[3]) });
  }
  return imageReferenceLine(references) === line ? references : null;
}

/** 📏️ References one canonical line always has room for: the longest one is 86 bytes and a separator. */
const REFERENCES_PER_LINE = Math.floor((ENVELOPE_REFERENCES_MAXIMUM_BYTES + 1) / 87);

/** ✍️ `references` as canonical lines: sorted, without repeats, as many lines as they need. */
export function imageReferenceLines(references: readonly ImageReference[]): string[] {
  const sorted = [...references].sort(order).filter((reference, at, all) => at === 0 || order(all[at - 1]!, reference) !== 0);
  return Array.from({ length: Math.ceil(sorted.length / REFERENCES_PER_LINE) }, (_, line) => imageReferenceLine(sorted.slice(line * REFERENCES_PER_LINE, (line + 1) * REFERENCES_PER_LINE))!);
}

/** 👁️ The references of every line; `null` when one line is not canonical, never fewer references. */
export function parseImageReferenceLines(lines: readonly string[]): readonly ImageReference[] | null {
  const parsed = lines.map(parseImageReferenceLine);
  return parsed.every((line) => line !== null) ? parsed.flatMap((line) => line) : null;
}
