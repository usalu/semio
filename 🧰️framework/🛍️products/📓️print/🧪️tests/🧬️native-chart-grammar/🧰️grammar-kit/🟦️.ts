/** 🧰️ Shared kit of the native grammar compilations: the equality check every compilation uses on records it compares, and the recorder that lets an adapter read both sides of those checks.
 *
 * @see ../🟦️.ts — the native grammar run that calls these compilations
 */

/** 🧾️ One numeric comparison of a compilation: what the compiled TeX probe published and what the independent reference computed. */
export type GrammarObservation = { readonly label: string; readonly actual: readonly number[]; readonly expected: readonly number[]; readonly tolerance: number };

let recording: GrammarObservation[] | undefined;

/** ⚖️ Checks numeric probes against independent expectations with the protocol's fixed precision. */
export function equal(actual: readonly number[], expected: readonly number[], label: string, tolerance = 1e-4): void {
  recording?.push({ label, actual: [...actual], expected: [...expected], tolerance });
  if (actual.length !== expected.length || actual.some((n, i) => !Number.isFinite(n) || Math.abs(n - expected[i]!) > tolerance)) throw new Error(`${label}: actual=${JSON.stringify(actual)}, expected=${JSON.stringify(expected)}`);
}

/** 📼️ Runs one compilation and returns every comparison it made, in order; a failed comparison still throws. */
export async function recordObservations(run: () => Promise<void>): Promise<readonly GrammarObservation[]> {
  const previous = recording, observed: GrammarObservation[] = [];
  recording = observed;
  try {
    await run();
  } finally {
    recording = previous;
  }
  return observed;
}

/** 🧮️ One side of the recorded comparisons as a labelled numeric projection; labels repeat across rows, so each carries its position. A published value inside the tolerance its compilation authored is reported as the reference value it was checked against, so the profile compares the verdict of that tolerance exactly. */
export function observationProjection(observed: readonly GrammarObservation[], side: "actual" | "expected"): Record<string, readonly number[]> {
  return Object.fromEntries(observed.map((entry, index) => [`${String(index).padStart(4, "0")} ${entry.label}`, side === "expected" ? entry.expected : entry.actual.map((value, at) => (Math.abs(value - entry.expected[at]!) <= entry.tolerance ? entry.expected[at]! : value))]));
}
