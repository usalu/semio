import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { csvParseRows } from "d3-dsv";
import { mean, min, max, sum, group } from "d3-array";
import Parser from "web-tree-sitter";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { runWeatherChecks } from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/🧪️tests/🔬️unit/🟦️.ts";

const [source, test, fixture] = ["✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/🧪️tests/🔬️unit/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/🧪️tests/🧫️fixtures/📈️summary/🔣️.json"];
const epw = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw").text();
const samples = csvParseRows(epw).slice(8).filter(row => row.length === 35).map(row => ({
  month: Number(row[1]), day: Number(row[2]), temperature: Number(row[6]),
  direct: Number(row[14]), diffuse: Number(row[15]),
}));
const law = await Bun.file(fixture!).json();
assert.equal(samples.length, law.hours);
let comparisons = 0;
const close = (actual: number | null | undefined, expected: number | null) => {
  if (actual == null || expected === null) assert.equal(actual ?? null, expected);
  else assert.ok(Math.abs(actual - expected) < 1e-9, `${actual} differs from ${expected}`);
  comparisons++;
};
for (const row of law.prefixCases) {
  const part = samples.slice(0, row.hours);
  const date = (record: typeof samples[number] | undefined) => record === undefined ? null : [record.month, record.day];
  assert.deepEqual(date(part[0]), row.firstMonthDay);
  assert.deepEqual(date(part.at(-1)), row.lastMonthDay);
  const temp = (record: typeof samples[number]) => record.temperature;
  close(mean(part, temp), row.meanDryBulbC);
  close(min(part, temp), row.minimumDryBulbC);
  close(max(part, temp), row.maximumDryBulbC);
  close(part.length === 0 ? null : sum(part, row => row.direct) / 1000, row.directNormalKwhM2);
  close(part.length === 0 ? null : sum(part, row => row.diffuse) / 1000, row.diffuseHorizontalKwhM2);
  const months = group(part, row => row.month);
  row.monthlyMeanDryBulbC.forEach((value: number | null, i: number) => close(mean(months.get(i + 1) ?? [], temp), value));
}
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const path of [source!, test!]) assert.equal(parser.parse(await Bun.file(path).text()).rootNode.hasError(), false, path);
const root = process.cwd();
const manifest = resolve("✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/📦️packages/🦀️rust/Cargo.toml");
for (const cfg of [[], ["test", "debug_assertions"]]) {
  const files = await readRustSourceClosureV1([resolve(source!)], root, cfg, path => readFile(path).catch(() => null), { manifestDirectory: dirname(manifest), generated() {}, compilerGenerated() {} });
  const counts = rustSourceCountsV1(files);
  assert.ok(counts.lines <= 4000, JSON.stringify(counts));
  console.log(JSON.stringify({ test: cfg.includes("test"), counts }));
}
console.log(`Matched ${comparisons} D3 climate aggregates across ${law.prefixCases.length} independently computed prefixes; ${runWeatherChecks()} existing weather schema and unit checks`);
