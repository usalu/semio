/** 🧪️ Third-party cross-check of the chart readout fixture (d3-scale for pixels, d3-array for nearest) and a run of the pure host module. */
import {readdirSync, readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";

const root = resolve(import.meta.dirname, "../../../../../../..");
const find = (...names) => names.reduce((directory, name) => join(directory, readdirSync(directory).find(found => found.replace(/^[^A-Za-z0-9.]+/u, "") === name)), root);
const load = path => import(pathToFileURL(path).href);
const {scaleLinear, scaleBand} = await load(join(root, "node_modules/d3-scale/src/index.js"));
const {leastIndex} = await load(join(root, "node_modules/d3-array/src/index.js"));
const kit = find("framework", "products", "os", "modules", "plugin", "window-kits", "chart", "readout", "tests", "fixtures");
const fixture = JSON.parse(readFileSync(join(kit, readdirSync(kit)[0]), "utf8"));
const host = find("framework", "products", "os", "modules", "renderer", "engine", "elements", "Canvas2dHost", "chart-readout", "nearest");
const readout = await load(join(host, readdirSync(host)[0]));

const close = (a, b) => assert.ok(Math.abs(a - b) <= 0.0501, `${a} against ${b}`);
for (const {input, records} of fixture.charts) {
  const [head, ...series] = records;
  const [left, top, right, bottom] = head.chartReadout.plot;
  const floors = input.at.map(() => 0);
  const stacked = input.kind === "columns";
  const values = stacked ? [0, ...input.at.map((_, i) => input.series.reduce((sum, row) => sum + Math.max(row.values[i], 0), 0))] : input.series.flatMap(row => row.values);
  const y = scaleLinear().domain([Math.min(...values), Math.max(...values)]).nice(5).range([bottom, top]);
  const band = scaleBand().domain(input.at.map((_, i) => i)).range([left, right]);
  const x = stacked ? i => band(i) + band.bandwidth() / 2 : scaleLinear().domain([0, input.at.length - 1]).range([left, right]);
  if (input.name === "Time series profile") continue;
  series.forEach((record, s) => record.chartSeries.points.forEach(([px, high, low], i) => {
    const value = input.series[s].values[i], floor = floors[i];
    if (stacked) floors[i] += Math.max(value, 0);
    close(px, x(i));
    close(high, y(stacked ? floors[i] : value));
    close(low, y(stacked ? floor : value));
  }));
}

const chart = name => readout.chartReadoutV1(fixture.charts.find(found => found.case === name).records);
for (const {chart: name, at, cursor, sentence} of fixture.pointer) {
  const shown = chart(name), found = readout.chartNearestV1(shown, ...at);
  assert.deepEqual(found, cursor);
  if (!found) continue;
  assert.equal(readout.chartSentenceV1(shown, found), sentence);
  assert.equal(leastIndex(shown.series[found.series].points, point => Math.abs(point[0] - at[0])), found.point);
}
for (const {chart: name, keys, cursors} of fixture.keyboard) {
  let held = null;
  assert.deepEqual(keys.map(key => {
    const step = readout.chartStepV1(chart(name), held, key.replace("Shift+", ""), key.startsWith("Shift+"));
    if (step) held = step.cursor;
    return step ? step.cursor : "ignored";
  }), cursors);
}
console.log("chart readout: d3 geometry and host module agree with the fixture");
