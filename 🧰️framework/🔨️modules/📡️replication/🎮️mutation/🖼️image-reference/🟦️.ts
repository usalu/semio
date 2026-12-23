/** 🖼️ The stored image an operation names, the TypeScript twin of the Rust `ImageReference`. The envelope line naming it is
 * written by `🧱️byte-reference`.
 * @see ./🦀️.rs */
import { ENVELOPE_REFERENCES_MAXIMUM_BYTES, storedReferenceLine } from "../🧱️byte-reference/🟦️.ts";

/** 📏️ References one canonical line always has room for: the longest one is 86 bytes and a separator. */
const REFERENCES_PER_LINE = Math.floor((ENVELOPE_REFERENCES_MAXIMUM_BYTES + 1) / 87);

/** 🖼️ One stored image an operation names: the extent and the root address of its tile tree, as 64 hex digits. */
export type ImageReference = Readonly<{ root: string; width: number; height: number }>;

const order = (left: ImageReference, right: ImageReference): number => (left.root !== right.root ? (left.root < right.root ? -1 : 1) : left.width !== right.width ? left.width - right.width : left.height - right.height);

/** ✍️ `references` as canonical lines: sorted, without repeats, as many lines as they need. */
export function imageReferenceLines(references: readonly ImageReference[]): string[] {
  const sorted = [...references].sort(order).filter((reference, at, all) => at === 0 || order(all[at - 1]!, reference) !== 0);
  return Array.from({ length: Math.ceil(sorted.length / REFERENCES_PER_LINE) }, (_, at) => storedReferenceLine(sorted.slice(at * REFERENCES_PER_LINE, (at + 1) * REFERENCES_PER_LINE))!);
}
