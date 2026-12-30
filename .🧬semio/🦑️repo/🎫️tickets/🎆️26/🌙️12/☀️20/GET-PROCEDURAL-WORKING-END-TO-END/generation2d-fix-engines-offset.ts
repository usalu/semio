/** 🪞️ Runs the Rust offset construction on the TS boolean engine to check the fixture areas. */
const R = "../../../../../../../🧰️framework/🔨️modules/";
const { BooleanJob } = await import(R + "◻️2d/🔀️booleans/🟦️.ts");
const { RetainedWorkLedger } = await import(R + "🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts");
const fixture = (await import(R + "◻️2d/🧱️regions/🧪️tests/🧫️fixtures/🔮️offset-oracle/🔣️.json")).default;
type P = [number, number];
const area = (r: P[]) => r.reduce((s, a, i) => { const b = r[(i + 1) % r.length]!; return s + (a[0] * b[1] - b[0] * a[1]) / 2; }, 0);
const oriented = (r: P[], ccw: boolean) => (area(r) > 0) !== ccw ? [...r].reverse() : r;
function run(operation: string, operands: P[][][]): P[][] {
  const job = new BooleanJob({ operation, operands: operands.map(contours => ({ contours, fillRule: "nonzero" })), epsilon: 1e-8, maxEdges: 262144, maxParameters: 1048576, maxAtomicEdges: 262144, maxSegments: 327680, maxWork: 1e9 });
  while (!job.advance(4096, new RetainedWorkLedger({ maximumItems: 1e6, maximumCopyBytes: 2 ** 30, maximumCapacityBytes: 2 ** 30, maximumReleaseBytes: 2 ** 30, maximumDepth: 64 })).done);
  const rings: P[][] = [];
  for (const s of job.result()) if (s.kind === "move") rings.push([s.to]); else if (s.kind === "line") rings.at(-1)!.push(s.to);
  return rings;
}
const out: Record<string, number> = {};
for (const c of fixture.cases) {
  if (c.refusal) continue;
  const input: P[][] = c.regions.flatMap((r: any) => [oriented(r.outer, true), ...r.holes.map((h: P[]) => oriented(h, false))]);
  const merged = run("union", [input, []]), d = Math.abs(c.distance), grow = c.distance > 0, strips: P[][] = [];
  for (const ring of merged) {
    const edges = ring.map((a, i) => { const b = ring[(i + 1) % ring.length]!, l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; return { a, b, side: (grow ? [u[1], -u[0]] : [-u[1], u[0]]) as P }; });
    for (const { a, b, side } of edges) strips.push(oriented([a, b, [b[0] + side[0] * d, b[1] + side[1] * d], [a[0] + side[0] * d, a[1] + side[1] * d]], true));
    edges.forEach((next, i) => {
      const prev = edges[(i + edges.length - 1) % edges.length]!;
      const turn = (prev.b[0] - prev.a[0]) * (next.b[1] - next.a[1]) - (prev.b[1] - prev.a[1]) * (next.b[0] - next.a[0]);
      if (!(grow ? turn > 0 : turn < 0)) return;
      const v = next.a, from = prev.side, to = next.side, at = (n: P): P => [v[0] + n[0] * d, v[1] + n[1] * d], polygon: P[] = [v, at(from)];
      const dot = from[0] * to[0] + from[1] * to[1];
      if (c.join.kind === "miter" && 1 + dot > 1e-9) { const k = d / (1 + dot), tip: P = [v[0] + (from[0] + to[0]) * k, v[1] + (from[1] + to[1]) * k]; if (Math.hypot(tip[0] - v[0], tip[1] - v[1]) <= c.join.limit * d) polygon.push(tip); }
      if (c.join.kind === "round") {
        const sweep = Math.atan2(from[0] * to[1] - from[1] * to[0], dot), step = 4 * Math.asin(Math.sqrt(Math.min(1, c.join.tolerance / d / 2))), n = Math.min(65536, Math.max(1, Math.ceil(Math.abs(sweep) / step))), base = Math.atan2(from[1], from[0]);
        for (let k = 1; k < n; k++) { const angle = base + sweep * k / n; polygon.push([v[0] + Math.cos(angle) * d, v[1] + Math.sin(angle) * d]); }
      }
      polygon.push(at(to));
      strips.push(oriented(polygon, true));
    });
  }
  const rings = run(grow ? "union" : "difference", [merged, strips]);
  const total = rings.reduce((s, r) => s + area(r), 0);
  out[c.name] = total;
  console.log(c.name, rings.filter(r => area(r) > 0).length, rings.filter(r => area(r) < 0).length, total, c.expected.area);
}
console.log(JSON.stringify(out));
