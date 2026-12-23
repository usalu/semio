/** 🧫️ Writes the gap steps of the materialization fixture and their expected ids and roots from the whole-image oracle. */
const folder = new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🪄️materialize/🧪️tests/", import.meta.url);
const path = decodeURIComponent(new URL("🧫️fixtures/🔣️.json", folder).pathname);
const { gapChain } = await import(decodeURIComponent(new URL("🔮️oracle/🟦️.ts", folder).pathname));
const fixture = await Bun.file(path).json();
const width = fixture.base.width;
const rows = (from: number, to: number, x: number, length: number, coverage: number) => Array.from({ length: to - from }, (_, at) => [(from + at) * width + x, length, coverage]);
const soft = (points: number[][], alpha: number) => ({ kind: "alphaStroke", points, size: 34, opacity: 0.6, hardness: 0.25, alpha });
const paint = (points: number[][], erase = false) => ({ kind: "stroke", points, size: 40, opacity: 0.5, hardness: 0.4, color: [230, 20, 120, 255], erase });
const ramp = (shape: string, start: number[], end: number[], alpha: number, dither: boolean, opacity: number) => ({ kind: "gradient", shape, start, end, stops: [{ at: 0, color: [0, 0, 0, alpha] }, { at: 65536, color: [255, 255, 255, alpha] }], dither, opacity });
const patch = (w: number, h: number, alpha: (at: number) => number) => Array.from({ length: w * h }, (_, at) => [(at * 7) % 256, (at * 13) % 256, (at * 29) % 256, alpha(at)]).flat();
const [a, b, c] = [[[20, 60], [150, 90], [240, 60]], [[240, 60], [100, 70], [60, 120]], [[60, 120], [200, 80], [130, 40]]];
const long = { count: 5000, x: 12, y: 30, span: 270 };
const blankWhite = { width, height: fixture.base.height, pixel: [255, 255, 255, 255] };
const blankClear = { width, height: fixture.base.height, pixel: [0, 0, 0, 0] };
fixture.gaps = [
  { normaliseMask: true },
  { operation: soft(a, 255) },
  { operation: { kind: "alphaFill", alpha: 128, opacity: 0.75 }, flood: { x: 1, y: 1, tolerance: 10 } },
  { maskGradient: ramp("linear", [0, 0], [300, 0], 255, false, 255) },
  { maskGradient: ramp("radial", [150, 100], [280, 100], 160, true, 200), selection: rows(20, 180, 40, 200, 180) },
  { write: { x: 122, y: 125, width: 12, height: 6, runs: [{ start: 3, length: 20 }, { start: 30, length: 1 }, { start: 40, length: 32 }], samples: patch(53, 1, (at) => (at * 5) % 256) } },
  { operation: soft(a, 0) },
  { strokePart: { operation: soft(b, 0), original: 5 }, unsplit: { original: 5, points: [...a, ...b.slice(1)] } },
  { blank: blankWhite },
  { maskGradient: ramp("linear", [0, 0], [300, 200], 255, false, 180), selection: rows(50, 150, 100, 100, 255) },
  { blank: blankClear },
  { operation: paint(a) },
  { strokePart: { operation: paint(b), original: 10 }, unsplit: { original: 10, points: [...a, ...b.slice(1)] } },
  { strokePart: { operation: paint(c), original: 10 }, unsplit: { original: 10, points: [...a, ...b.slice(1), ...c.slice(1)] } },
  { operation: { ...paint([]), size: 9, opacity: 0.35 }, long },
  { strokePart: { operation: { ...paint([]), size: 15, opacity: 0.4, color: [10, 200, 90, 255] }, original: 14 }, long: { count: 3000, x: 20, y: 110, span: 200 }, selection: rows(100, 190, 30, 220, 160) },
  { write: { x: 100, y: 110, width: 56, height: 40, runs: [], samples: patch(56, 40, () => 255) } },
  { operation: paint(a, true) },
  { strokePart: { operation: paint(b, true), original: 16 }, unsplit: { original: 16, points: [...a, ...b.slice(1)] } },
];
fixture.expectedGaps = await gapChain(fixture);
const text = JSON.stringify(fixture, null, 2);
await Bun.write(path, text + "\n");
console.log(fixture.expectedGaps.map((step: { width: number; height: number; root: string }) => `${step.width}x${step.height} ${step.root.slice(0, 8)}`).join("\n"));
