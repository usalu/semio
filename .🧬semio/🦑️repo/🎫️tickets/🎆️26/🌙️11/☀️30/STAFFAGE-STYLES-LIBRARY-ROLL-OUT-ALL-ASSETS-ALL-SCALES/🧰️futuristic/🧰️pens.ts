/** ✒️ The futuristic pens of every scale as proposed in the scale rules; the registry carries 1:50 only until the coordinator adds the others, so the atelier tools complete the style in memory.
 * @see ../🎚️futuristic-scale-rules.md
 */
export const PENS = {
  "50": { body: 0.18, detail: 0.13, texture: 0.09, glazing: 0.13, ground: 0.18 },
  "100": { body: 0.15, detail: 0.11, texture: 0.08, glazing: 0.11, ground: 0.15 },
  "200": { body: 0.13, detail: 0.09, texture: 0.07, glazing: 0.09, ground: 0.13 },
  "500": { body: 0.11, detail: 0.08, texture: 0.06, glazing: 0.08, ground: 0.11 },
} as const;

/** 🧩️ The style with the pens of every scale; says so once when the registry lacks one. */
export function completed<T extends { pens: Record<string, unknown> }>(style: T): T {
  const missing = Object.keys(PENS).filter((s) => style.pens[s] === undefined);
  if (missing.length > 0) console.log(`(registry has no futuristic pens for ${missing.join(", ")}: proposed pens used in memory)`);
  return { ...style, pens: { ...PENS, ...style.pens } };
}
