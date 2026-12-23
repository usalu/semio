/** 🧫️ Writes the expected ids and roots into the materialization fixture from the whole-image oracle. */
const folder = new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🪄️materialize/🧪️tests/", import.meta.url);
const path = decodeURIComponent(new URL("🧫️fixtures/🔣️.json", folder).pathname);
const { chain, selectedChain } = await import(decodeURIComponent(new URL("🔮️oracle/🟦️.ts", folder).pathname));
const fixture = await Bun.file(path).json();
const width = fixture.base.width;
const rows = (from: number, to: number, x: number, length: number, coverage: (row: number) => number) => Array.from({ length: to - from }, (_, at) => [(from + at) * width + x, length, coverage(at)]);
const stroke = { kind: "stroke", points: [[10, 40], [280, 40]], size: 30, opacity: 0.8, hardness: 0.5, color: [220, 30, 30, 255], erase: false };
fixture.selected = [
  { operation: stroke, selection: rows(30, 50, 100, 90, (row) => 40 + row * 10) },
  { operation: { kind: "fill", color: [30, 220, 90, 255] }, mask: true, selection: rows(10, 190, 120, 140, (row) => (row < 8 ? row * 32 : 255)) },
  { operation: { kind: "blur", value: 2 }, selection: rows(120, 170, 30, 90, () => 180) },
  { operation: { kind: "invert" }, selection: [[3000, 9000, 255], [12000, 600, 90], [45000, 301, 255]] },
  { operation: { kind: "fill", color: [0, 0, 255, 255] }, flood: { x: 2, y: 2, tolerance: 255 }, selection: rows(0, 60, 0, 70, (row) => (row === 30 ? 0 : 200)) },
  { operation: { kind: "invert" }, selection: [] },
];
fixture.expected = await chain(fixture);
fixture.expectedSelected = await selectedChain(fixture);
const text = JSON.stringify(fixture, null, 2);
await Bun.write(path, text + "\n");
console.log([...fixture.expected, ...fixture.expectedSelected].map((step: { width: number; height: number; root: string }) => `${step.width}x${step.height} ${step.root.slice(0, 8)}`).join("\n"));
