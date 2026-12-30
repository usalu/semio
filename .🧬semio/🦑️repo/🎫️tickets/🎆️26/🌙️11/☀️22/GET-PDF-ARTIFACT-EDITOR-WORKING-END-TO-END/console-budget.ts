/** 🧰️ Optional bounded console capture; the default keeps the existing unlimited journey behavior. */
export function consoleBudget(limit: number | undefined, write: (line: string) => void, faults: string[]) {
  if (limit !== undefined && (!Number.isSafeInteger(limit) || limit < 1)) throw new Error("Invalid console limit");
  let bytes = 0, dropped = 0, faultsDropped = 0;
  return {
    write(line: string) {
      const size = Buffer.byteLength(line);
      if (limit !== undefined && bytes + size > limit) { dropped++; return; }
      bytes += size; write(line);
    },
    fault(line: string) {
      if (limit !== undefined && faults.length >= 64) { faultsDropped++; return; }
      faults.push(line);
    },
    stats() { return { bytes, dropped, faultsDropped, limit: limit ?? null }; },
  };
}
