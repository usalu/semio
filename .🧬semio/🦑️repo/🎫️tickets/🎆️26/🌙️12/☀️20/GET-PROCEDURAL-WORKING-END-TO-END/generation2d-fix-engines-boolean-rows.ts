/** ➕️ Appends the holed, collinear, self-crossing and n-ary rows to the boolean fixture; areas come from the point-winding checked TS engine. */
const R = "../../../../../../../🧰️framework/🔨️modules/";
const { BooleanJob } = await import(R + "◻️2d/🔀️booleans/🟦️.ts");
const { RetainedWorkLedger } = await import(R + "🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts");
const file = new URL(R + "◻️2d/🔀️booleans/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url).pathname.split("/").map(decodeURIComponent).join("/");
type P = [number, number];
const box = (x0: number, y0: number, x1: number, y1: number): P[] => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
const rev = (r: P[]) => [...r].reverse();
const nz = (...contours: P[][]) => ({ contours, fillRule: "nonzero" });
const eo = (...contours: P[][]) => ({ contours, fillRule: "evenodd" });
const donut = () => nz(box(0, 0, 12, 12), rev(box(3, 3, 9, 9)));
const offsetDonut = () => nz(box(6, 2, 16, 14), rev(box(8, 5, 12, 11)));
const bowtie: P[] = [[0, 0], [8, 8], [8, 0], [0, 8]];
const overlapLoop: P[] = [[0, 0], [10, 0], [10, 10], [4, 10], [4, 4], [14, 4], [14, 14], [0, 14]];
const cases: [string, string, unknown[]][] = [
  ...["union", "difference", "intersection", "xor"].map(o => [`holed operands ${o}`, o, [donut(), offsetDonut()]] as [string, string, unknown[]]),
  ["second operand fills the hole exactly", "union", [donut(), nz(box(3, 3, 9, 9))]],
  ["second operand fills the hole exactly xor", "xor", [donut(), nz(box(3, 3, 9, 9))]],
  ["partly shared edge union", "union", [nz(box(0, 0, 8, 6)), nz(box(8, 2, 14, 4))]],
  ["partly shared edge difference keeps the subject", "difference", [nz(box(0, 0, 8, 6)), nz(box(8, 2, 14, 4))]],
  ["collinear overlapping edges intersection", "intersection", [nz(box(0, 0, 10, 6)), nz(box(4, 0, 14, 6))]],
  ["collinear overlapping edges xor", "xor", [nz(box(0, 0, 10, 6)), nz(box(4, 0, 14, 6))]],
  ["coincident operands with opposite winding difference", "difference", [nz(box(0, 0, 10, 6)), nz(rev(box(0, 0, 10, 6)))]],
  ["self crossing bowtie xor square", "xor", [nz(bowtie), nz(box(0, 0, 4, 8))]],
  ["doubly wound loop fills under nonzero", "union", [nz(overlapLoop)]],
  ["doubly wound loop opens under evenodd", "union", [eo(overlapLoop)]],
  ["three input xor keeps odd coverage", "xor", [nz(box(0, 0, 9, 6)), nz(box(3, 0, 12, 6)), nz(box(6, 0, 15, 6))]],
  ["four input intersection", "intersection", [nz(box(0, 0, 10, 10)), nz(box(2, 0, 12, 10)), nz(box(0, 3, 10, 13)), nz(box(1, 1, 8, 8))]],
];
const rows = await Bun.file(file).json();
const base = rows[0].input;
const added = cases.filter(([name]) => !rows.some((r: any) => r.name === name)).map(([name, operation, operands]) => {
  const input = { ...base, operation, operands };
  const job = new BooleanJob(input);
  while (!job.advance(4096, new RetainedWorkLedger({ maximumItems: 1e6, maximumCopyBytes: 2 ** 30, maximumCapacityBytes: 2 ** 30, maximumReleaseBytes: 2 ** 30, maximumDepth: 64 })).done);
  const rings: P[][] = [];
  for (const s of job.result()) if (s.kind === "move") rings.push([s.to]); else if (s.kind === "line") rings.at(-1)!.push(s.to);
  const area = rings.reduce((t, r) => t + r.reduce((s, a, i) => { const b = r[(i + 1) % r.length]!; return s + (a[0] * b[1] - b[0] * a[1]) / 2; }, 0), 0);
  console.log(name, area, rings.length);
  return { name, input, expected: { area, contours: rings.length } };
});
const text = await Bun.file(file).text();
const indent = /\n( +)\{/.exec(text)![1]!.length;
await Bun.write(file, text.trimEnd().slice(0, -1).trimEnd() + ",\n" + JSON.stringify(added, null, indent).slice(2, -2) + "\n]\n");
