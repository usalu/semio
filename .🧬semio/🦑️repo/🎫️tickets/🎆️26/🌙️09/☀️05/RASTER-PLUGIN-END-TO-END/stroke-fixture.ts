import { writeFileSync } from "node:fs";
const S = process.argv[2]!;
const k = await import(`${S}/🧮️kernel/🟦️.ts`);
const width = 24, height = 16;
const selection: number[][] = [];
const rect = (x: number, y: number, w: number, h: number, a: number) => { for (let r = y; r < y + h; r++) selection.push([r * width + x, w, a]); };
rect(3, 3, 9, 8, 255);
rect(12, 4, 1, 6, 120);
rect(19, 0, 5, 5, 255);
rect(16, 12, 1, 1, 200);
const source = k.decodeRuns(selection, width * height);
selection.sort((a, b) => a[0]! - b[0]!);
const cases = [] as unknown[];
for (const position of ["inside", "center", "outside"]) for (const strokeWidth of [1, 2, 3, 6]) cases.push({ width: strokeWidth, position, runs: k.encodeRuns(k.strokeCoverage(source, width, height, strokeWidth, position)) });
const rectangle = { kind: "rectangle", x: 10, y: 10, width: 20, height: 10 };
const ellipse = { kind: "ellipse", x: 8, y: 8, width: 40, height: 24 };
const shapes = [
  { id: "rectangle-inside", shape: rectangle, strokeWidth: 4, position: "inside", area: 176, areaTolerance: 1, painted: [[11, 11], [29, 19], [20, 12]], clear: [[9, 9], [20, 15], [31, 15]] },
  { id: "rectangle-center", shape: rectangle, strokeWidth: 4, position: "center", area: 240, areaTolerance: 1, painted: [[8, 8], [11, 11], [31, 21]], clear: [[7, 15], [20, 15], [32, 15]] },
  { id: "rectangle-outside", shape: rectangle, strokeWidth: 4, position: "outside", area: 304, areaTolerance: 1, painted: [[6, 6], [9, 15], [33, 23]], clear: [[11, 11], [20, 15], [34, 15]] },
  { id: "ellipse-inside", shape: ellipse, strokeWidth: 3, position: "inside", area: 272.4, areaTolerance: 8, painted: [[9, 20], [28, 9]], clear: [[6, 20], [28, 20]] },
  { id: "ellipse-center", shape: ellipse, strokeWidth: 3, position: "center", area: 303.6, areaTolerance: 8, painted: [[8, 20], [28, 8]], clear: [[5, 20], [28, 20]] },
  { id: "ellipse-outside", shape: ellipse, strokeWidth: 3, position: "outside", area: 329.9, areaTolerance: 8, painted: [[6, 20], [28, 6]], clear: [[10, 20], [28, 20]] },
];
const settings = [
  { width: 1, position: "inside", opacity: 1, valid: true }, { width: 256, position: "outside", opacity: 100, valid: true },
  { width: 0, position: "center", opacity: 50, valid: false }, { width: 257, position: "center", opacity: 50, valid: false },
  { width: 3, position: "middle", opacity: 50, valid: false }, { width: 3, position: "center", opacity: 0, valid: false }, { width: 3, position: "center", opacity: 101, valid: false },
];
const colors = [{ color: "#2878dc", opacity: 100, rgba: "#2878dcff" }, { color: "#2878dc", opacity: 50, rgba: "#2878dc80" }, { color: "#000000", opacity: 1, rgba: "#00000003" }];
const line = (key: string, rows: unknown[]) => `  ${JSON.stringify(key)}: [\n${rows.map((row) => `    ${JSON.stringify(row)}`).join(",\n")}\n  ]`;
writeFileSync(`${S}/🧪️tests/🧫️fixtures/🔣️.json`, `{\n  "width": ${width},\n  "height": ${height},\n  "selection": ${JSON.stringify(selection)},\n${line("cases", cases)},\n${line("shapes", shapes)},\n${line("settings", settings)},\n${line("colors", colors)}\n}\n`);
