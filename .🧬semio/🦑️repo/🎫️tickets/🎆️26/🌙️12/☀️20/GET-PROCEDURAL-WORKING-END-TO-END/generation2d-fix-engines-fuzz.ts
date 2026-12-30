/** 🎲️ Random grid polygons (coincident, collinear, self-crossing edges) through the TS boolean engine against point winding. */
const R = "../../../../../../../🧰️framework/🔨️modules/";
const { BooleanJob } = await import(R + "◻️2d/🔀️booleans/🟦️.ts");
const { RetainedWorkLedger } = await import(R + "🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts");
type P = [number, number];
const ledger = () => new RetainedWorkLedger({ maximumItems: 1e6, maximumCopyBytes: 2 ** 30, maximumCapacityBytes: 2 ** 30, maximumReleaseBytes: 2 ** 30, maximumDepth: 64 });
export function run(input: any): P[][] {
  const job = new BooleanJob(input);
  for (let at = 0; at < 1e7; at++) if (job.advance(4096, ledger()).done) {
    const rings: P[][] = [];
    for (const s of job.result()) if (s.kind === "move") rings.push([s.to]); else if (s.kind === "line") rings.at(-1)!.push(s.to);
    return rings;
  }
  throw Error("unterminated");
}
export const winding = (rings: P[][], p: P) => rings.reduce((total, ring) => ring.reduce((w, a, i) => {
  const b = ring[(i + 1) % ring.length]!, c = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
  return a[1] <= p[1] && b[1] > p[1] && c > 0 ? w + 1 : a[1] > p[1] && b[1] <= p[1] && c < 0 ? w - 1 : w;
}, total), 0);
/** 📏️ Area-independent check: scanline sample points compare output winding with operand winding. */
function mismatch(c: any): boolean {
  let output: P[][];
  try { output = run({ ...base, ...c }); } catch { return true; }
  for (let i = 0; i < 80; i++) for (let j = 0; j < 80; j++) {
    const p: P = [-1 + i * 0.1137 + 0.00131, -1 + j * 0.1141 + 0.00077];
    const inside = c.operands.map((o: any) => { const w = winding(o.contours, p); return o.fillRule === "evenodd" ? w % 2 !== 0 : w !== 0; });
    const expected = inside.slice(1).reduce((a: boolean, b: boolean) => c.operation === "union" ? a || b : c.operation === "difference" ? a && !b : c.operation === "intersection" ? a && b : a !== b, inside[0]);
    if ((winding(output, p) !== 0) !== expected) return true;
  }
  return false;
}
/** ✂️ Greedy removal of operands, contours and vertices while the case still fails. */
function shrink(c: any): any {
  for (let changed = true; changed;) {
    changed = false;
    const candidates: any[] = [];
    c.operands.forEach((o: any, i: number) => {
      if (c.operands.length > 1) candidates.push({ ...c, operands: c.operands.filter((_: any, k: number) => k !== i) });
      o.contours.forEach((r: P[], j: number) => {
        const put = (contours: P[][]) => ({ ...c, operands: c.operands.map((x: any, k: number) => k === i ? { ...x, contours } : x) });
        candidates.push(put(o.contours.filter((_: any, k: number) => k !== j)));
        r.forEach((_, v) => candidates.push(put(o.contours.map((q: P[], k: number) => k === j ? q.filter((_, u) => u !== v) : q))));
      });
    });
    for (const candidate of candidates) if (mismatch(candidate)) { c = candidate; changed = true; break; }
  }
  return c;
}
const base = { epsilon: 1e-8, maxEdges: 65536, maxParameters: 262144, maxAtomicEdges: 65536, maxSegments: 65536, maxWork: 10000000 };
let seed = 7;
const random = (n: number) => (seed = (seed * 48271) % 2147483647) % n;
let failures = 0;
const total = Number(process.argv[2] ?? 3000);
for (let trial = 0; trial < total; trial++) {
  const size = 3 + random(5);
  const ring = (): P[] => {
    const kind = random(3), x = random(size), y = random(size), w = 1 + random(size), h = 1 + random(size);
    const points: P[] = kind === 0 ? [[x, y], [x + w, y], [x + w, y + h], [x, y + h]] : Array.from({ length: kind === 1 ? 3 : 4 + random(3) }, () => [random(size + 1), random(size + 1)] as P);
    return random(2) ? points.reverse() : points;
  };
  const operands = Array.from({ length: 2 + (random(4) === 0 ? 1 : 0) }, () => ({ contours: Array.from({ length: 1 + random(3) }, ring), fillRule: random(2) ? "nonzero" : "evenodd" }));
  const operation = (["union", "difference", "intersection", "xor"] as const)[random(4)]!;
  if (mismatch({ operation, operands })) { failures++; if (failures <= 6) console.log(trial, JSON.stringify(shrink({ operation, operands }))); }
}
console.log({ total, failures });
