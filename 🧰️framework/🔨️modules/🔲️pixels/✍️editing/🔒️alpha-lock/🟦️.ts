/** 🔒️ The transparency lock of a layer, the twin of `🦀️.rs`: an edit recolours pixels but never changes their transparency. */

/** 🔒️ `after` under the alpha of `before`; a pixel that was, or would become, fully transparent stays as it was. */
export function lockAlpha(before: Uint8Array, after: Uint8Array): Uint8Array {
  if (before.length !== after.length || before.length % 4 !== 0) throw new RangeError("RGBA8 extents differ");
  const out = after.slice();
  for (let at = 0; at < out.length; at += 4) {
    if (before[at + 3] === 0 || out[at + 3] === 0) out.set(before.subarray(at, at + 4), at);
    else out[at + 3] = before[at + 3]!;
  }
  return out;
}
