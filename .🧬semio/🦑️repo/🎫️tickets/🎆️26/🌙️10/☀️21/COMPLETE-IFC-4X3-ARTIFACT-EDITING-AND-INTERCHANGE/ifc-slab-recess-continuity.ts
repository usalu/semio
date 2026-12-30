/** 🧱 Admit only separated, aligned, strictly blind top recesses alongside through openings. */
export function applySlabRecessContinuity(source: string): string {
  const replace = (before: string, after: string) => {
    if (source.split(before).length !== 2) throw Error(`slab-recess.continuity-seam: ${before}`);
    source = source.replace(before, after);
  };
  replace('if (kind?.kind !== "enum" || kind.value !== "OPENING") throw Error("slab-cut.void");', 'if (kind?.kind !== "enum" || (kind.value !== "OPENING" && kind.value !== "RECESS")) throw Error("slab-cut.void");');
  replace('      || !(z < 0 && z + cutDepth > d)) throw Error("slab-cut.dimension");', `      || !(kind.value === "OPENING" ? z < 0 && z + cutDepth > d :
        z > 16 * Number.EPSILON * Math.max(1, d) && z < d - 16 * Number.EPSILON * Math.max(1, d) && z + cutDepth > d)) throw Error("slab-cut.dimension");`);
  return source;
}
