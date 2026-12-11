/** 📦 Compares the exact visible source owner and its document after a refused archive. */
export function unchangedArchiveOwner(before, after) {
  return before.owner === after.owner && ["owners", "pages", "frames"].every(key => JSON.stringify(before[key]) === JSON.stringify(after[key]));
}
