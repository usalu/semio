/** 📏️ Bounds both renderer implementations by the same neutral line-diff contract. */
import lineDiffSchema from "./🧬️schema/🔣️.json";
export const LINE_DIFF_LIMITS = Object.freeze({ maxLines: lineDiffSchema.properties.maxLines.const, maxBytes: lineDiffSchema.properties.maxBytes.const, maxCells: lineDiffSchema.properties.maxCells.const, maxBitsetBytes: lineDiffSchema.properties.maxBitsetBytes.const, maxWork: lineDiffSchema.properties.maxWork.const, synchronousCodeUnits: lineDiffSchema.properties.synchronousCodeUnits.const, synchronousCells: lineDiffSchema.properties.synchronousCells.const });

export type LineDiffKind = "equal" | "add" | "remove";
export type LineDiffRow = { readonly kind: LineDiffKind; readonly text: string; readonly beforeNo?: number; readonly afterNo?: number };
export type LineDiffResult = { readonly kind: "complete"; readonly lines: readonly LineDiffRow[] } | { readonly kind: "budget-exhausted" | "invalid-text" };
type LineDiffLimits = Readonly<typeof LINE_DIFF_LIMITS>;
type LineDiffProgress = { readonly kind: "pending"; readonly compared: number; readonly total: number };

/** ⚖️ The deterministic line work, yielding between bounded groups of comparisons. For fallback row i, the first b - j bits encode LCS increments for the reversed after suffix; ranks[i,w] counts set bits before word w. */
export function* lineDiffWork(beforeText: string, afterText: string, limits: LineDiffLimits = LINE_DIFF_LIMITS): Generator<LineDiffProgress, LineDiffResult, void> {
  const { maxLines, maxBytes, maxCells, maxWork } = limits;
  if (beforeText.length + afterText.length > maxBytes + 2 * maxLines) return { kind: "budget-exhausted" };
  const before = beforeText.split("\n", maxLines + 1);
  const after = afterText.split("\n", maxLines + 1);
  if (before.length > maxLines || after.length > maxLines) return { kind: "budget-exhausted" };
  if (!beforeText.isWellFormed() || !afterText.isWellFormed()) return { kind: "invalid-text" };
  const encoder = new TextEncoder();
  const left = before.map(line => encoder.encode(line));
  const right = after.map(line => encoder.encode(line));
  const encodedBytes = left.reduce((total, line) => total + line.length, 0) + right.reduce((total, line) => total + line.length, 0);
  if (encodedBytes > maxBytes) return { kind: "budget-exhausted" };

  const sliceWork = 32768;
  const exhausted = Symbol();
  let work = 0;
  let nextYield = sliceWork;
  const spend = (): void => {
    if (work >= maxWork) throw exhausted;
    work += 1;
  };
  const equalBytes = (a: Uint8Array, b: Uint8Array): boolean => {
    spend();
    if (a.length !== b.length) return false;
    for (let i = 0; i < a.length; i++) {
      spend();
      if (a[i] !== b[i]) return false;
    }
    return true;
  };
  const checkpoint = (): LineDiffProgress | null => {
    if (work < nextYield) return null;
    nextYield = work + sliceWork;
    return { kind: "pending", compared: work, total: maxWork };
  };
  const equal = (i: number,j: number): LineDiffRow => ({ kind: "equal", text: before[i]!, beforeNo: i + 1, afterNo: j + 1 });
  const removed = (i: number): LineDiffRow => ({ kind: "remove", text: before[i]!, beforeNo: i + 1 });
  const added = (j: number): LineDiffRow => ({ kind: "add", text: after[j]!, afterNo: j + 1 });
  const n = left.length;
  const m = right.length;
  try {
    const lines: LineDiffRow[] = [];
    let start = 0;
    while (start < n && start < m && equalBytes(left[start]!, right[start]!)) {
      lines.push(equal(start, start));
      start += 1;
      const progress = checkpoint();
      if (progress) yield progress;
    }
    if (start === n && start === m) return { kind: "complete", lines };
    if (n === m && start < n) equalBytes(left[start]!, right[start]!);

    if (m > n) {
      const prefix = m - n;
      let suffixMatches = true;
      for (let i = start; i < n; i++) {
        if (!equalBytes(left[i]!,right[prefix + i]!)) { suffixMatches = false; break; }
        const progress = checkpoint();
        if (progress) yield progress;
      }
      if (suffixMatches) {
        let prefixUnique = true;
        for (let j = start; j < start + prefix && prefixUnique; j++) {
          for (let i = start; i < n; i++) {
            if (equalBytes(right[j]!,left[i]!)) { prefixUnique = false; break; }
            const progress = checkpoint();
            if (progress) yield progress;
          }
        }
        if (prefixUnique) {
          for (let j = start; j < start + prefix; j++) lines.push(added(j));
          for (let i = start; i < n; i++) lines.push(equal(i, prefix + i));
          return { kind: "complete", lines };
        }
      }
    }
    const width = m - start + 1;
    const cells = (n - start + 1) * width;
    if (cells > LINE_DIFF_LIMITS.synchronousCells) {
      let leftEnd = n;
      let rightEnd = m;
      while (leftEnd > start && rightEnd > start && equalBytes(left[leftEnd - 1]!, right[rightEnd - 1]!)) {
        leftEnd -= 1;
        rightEnd -= 1;
        const progress = checkpoint();
        if (progress) yield progress;
      }
      const middle = new Set<string>();
      const suffix = new Set<string>();
      let disjoint = true;
      for (let i = leftEnd; i < n; i++) {
        for (let byte = 0; byte <= left[i]!.length; byte++) spend();
        suffix.add(before[i]!);
        const progress = checkpoint();
        if (progress) yield progress;
      }
      for (let i = start; i < leftEnd; i++) {
        for (let byte = 0; byte <= left[i]!.length; byte++) spend();
        if (suffix.has(before[i]!)) { disjoint = false; break; }
        middle.add(before[i]!);
        const progress = checkpoint();
        if (progress) yield progress;
      }
      for (let j = start; disjoint && j < rightEnd; j++) {
        for (let byte = 0; byte <= right[j]!.length; byte++) spend();
        if (middle.has(after[j]!) || suffix.has(after[j]!)) { disjoint = false; break; }
        const progress = checkpoint();
        if (progress) yield progress;
      }
      if (disjoint) {
        for (let i = start; i < leftEnd; i++) {
          spend();
          lines.push(removed(i));
          const progress = checkpoint();
          if (progress) yield progress;
        }
        for (let j = start; j < rightEnd; j++) {
          spend();
          lines.push(added(j));
          const progress = checkpoint();
          if (progress) yield progress;
        }
        for (let i = 0; i < n - leftEnd; i++) {
          spend();
          lines.push(equal(leftEnd + i, rightEnd + i));
          const progress = checkpoint();
          if (progress) yield progress;
        }
        return { kind: "complete", lines };
      }
    }
    if (cells > maxCells) {
      const a = n - start, b = m - start, words = Math.ceil(b / 32), stride = words + 1;
      const ids = new Map<string, number>(), beforeIds: number[] = [], afterIds: number[] = [];
      for (let side = 0; side < 2; side++) {
        const source = side === 0 ? before : after, encoded = side === 0 ? left : right, target = side === 0 ? beforeIds : afterIds;
        for (let i = start; i < source.length; i++) {
          for (let byte = 0; byte <= encoded[i]!.length; byte++) {
            spend();
            const progress = checkpoint();
            if (progress) yield progress;
          }
          let id = ids.get(source[i]!);
          if (id === undefined) { id = ids.size; ids.set(source[i]!, id); }
          target.push(id);
        }
      }
      const distinct = new Set<number>();
      for (const id of afterIds) {
        spend();
        distinct.add(id);
        const progress = checkpoint();
        if (progress) yield progress;
      }
      if (((a + 1) * (words + stride) + distinct.size * words) * Uint32Array.BYTES_PER_ELEMENT > limits.maxBitsetBytes) return { kind: "budget-exhausted" };
      const masks = new Map<number, Uint32Array>();
      for (let j = 0; j < b; j++) {
        spend();
        const id = afterIds[b - 1 - j]!;
        let mask = masks.get(id);
        if (!mask) {
          for (let word = 0; word < words; word++) {
            spend();
            const progress = checkpoint();
            if (progress) yield progress;
          }
          mask = new Uint32Array(words);
          masks.set(id, mask);
        }
        const word = j >>> 5;
        mask[word] = mask[word]! | (1 << (j & 31));
        const progress = checkpoint();
        if (progress) yield progress;
      }
      const rows = new Uint32Array((a + 1) * words), ranks = new Uint32Array((a + 1) * stride);
      const pop = (input: number): number => {
        let value = input - ((input >>> 1) & 0x55555555);
        value = (value & 0x33333333) + ((value >>> 2) & 0x33333333);
        return (((value + (value >>> 4)) & 0x0f0f0f0f) * 0x01010101) >>> 24;
      };
      for (let i = a - 1; i >= 0; i--) {
        let carry = 1, borrow = 0, sum = 0; const mask = masks.get(beforeIds[i]!);
        for (let w = 0; w < words; w++) {
          spend();
          const previous = rows[(i + 1) * words + w]!;
          const x = ((mask?.[w] ?? 0) | previous) >>> 0;
          const y = ((previous << 1) | carry) >>> 0;
          carry = previous >>> 31;
          const difference = x - y - borrow;
          borrow = difference < 0 ? 1 : 0;
          const value = (x & ~(difference >>> 0)) >>> 0;
          rows[i * words + w] = value;
          sum += pop(value);
          ranks[i * stride + w + 1] = sum;
          const progress = checkpoint();
        if (progress) yield progress;
        }
      }
      const suffix = (i: number, j: number): number => {
        const bits = b - j, word = bits >>> 5, bit = bits & 31;
        return ranks[i * stride + word]! + (bit ? pop(rows[i * words + word]! & ((2 ** bit - 1) >>> 0)) : 0);
      };
      let i = 0, j = 0;
      while (i < a && j < b) {
        spend();
        if (beforeIds[i] === afterIds[j]) { lines.push(equal(start + i, start + j)); i++; j++; }
        else if (suffix(i + 1, j) >= suffix(i, j + 1)) { lines.push(removed(start + i)); i++; }
        else { lines.push(added(start + j)); j++; }
        const progress = checkpoint();
        if (progress) yield progress;
      }
      while (i < a) { spend(); lines.push(removed(start + i)); i++; const progress = checkpoint(); if (progress) yield progress; }
      while (j < b) { spend(); lines.push(added(start + j)); j++; const progress = checkpoint(); if (progress) yield progress; }
      return { kind: "complete", lines };
    }
    const table = new Uint32Array(cells);
    for (let i = n - start - 1; i >= 0; i--) {
      for (let j = m - start - 1; j >= 0; j--) {
        spend();
        const value = equalBytes(left[start + i]!,right[start + j]!)
          ? table[(i + 1) * width + j + 1]! + 1
          : Math.max(table[(i + 1) * width + j]!, table[i * width + j + 1]!);
        table[i * width + j] = value;
        const progress = checkpoint();
        if (progress) yield progress;
      }
    }

    let i = start;
    let j = start;
    while (i < n && j < m) {
      if (equalBytes(left[i]!,right[j]!)) {
        lines.push(equal(i, j));
        i += 1;
        j += 1;
      } else if (table[(i - start + 1) * width + j - start]! >= table[(i - start) * width + j - start + 1]!) {
        lines.push(removed(i));
        i += 1;
      } else {
        lines.push(added(j));
        j += 1;
      }
      const progress = checkpoint();
      if (progress) yield progress;
    }
    while (i < n) { spend(); lines.push(removed(i)); i++; }
    while (j < m) { spend(); lines.push(added(j)); j++; }
    return { kind: "complete", lines };
  } catch (error) {
    if (error === exhausted) return { kind: "budget-exhausted" };
    throw error;
  }
}

export type LineDiffUpdate = LineDiffProgress | LineDiffResult;
/** 📮️ Schedules at most one continuation and retires its unfinished work on cancellation. */
export function driveLineDiff(
  work: Generator<LineDiffProgress, LineDiffResult, void>,
  schedule: (run: () => void) => () => void,
  publish: (update: LineDiffUpdate) => void,
): () => void {
  let stopped = false;
  let cancelPending: () => void;
  const advance = (): void => {
    if (stopped) return;
    const step = work.next();
    if (step.done) stopped = true;
    publish(step.value);
    if (!stopped) cancelPending = schedule(advance);
  };
  cancelPending = schedule(advance);
  return () => {
    if (stopped) return;
    stopped = true;
    cancelPending();
    work.return({ kind: "budget-exhausted" });
  };
}
