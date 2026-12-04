import { readFileSync } from "node:fs";
import { csvParse } from "d3-dsv";
import { createCanvas } from "@napi-rs/canvas";

const root = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧮️ui-batch/";
const rows = csvParse(readFileSync(`${root}sequence.csv`, "utf8"), (row) => Object.fromEntries(Object.entries(row).map(([key, value]) => [key, Number(value)])));
let previous;
let group = 0;
for (const row of rows) {
  const same = previous && row.pieces === 1 && previous.pieces === 1 && row.layer === previous.layer && row.overlay === previous.overlay && row.packet_overlay === previous.packet_overlay && row.item === previous.item + 1 && row.x === previous.x;
  if (!same) group++;
  if (group !== row.group) throw new Error(`expected group ${row.group}, got ${group}`);
  previous = row;
}
console.log(`${rows.length} shared sequence rows agree`);
const alpha = csvParse(readFileSync(`${root}alpha.csv`, "utf8"), (row) => Object.fromEntries(Object.entries(row).map(([key, value]) => [key, Number(value)])));
for (const row of alpha) {
  const context = createCanvas(1, 1).getContext("2d");
  context.fillStyle = "white";
  context.fillRect(0, 0, 1, 1);
  for (const index of [1, 2]) {
    context.fillStyle = `rgba(${row[`r${index}`]},${row[`g${index}`]},${row[`b${index}`]},${row[`a${index}`] / 255})`;
    context.fillRect(0, 0, 1, 1);
  }
  const actual = [...context.getImageData(0, 0, 1, 1).data].slice(0, 3);
  if (actual.some((value, index) => value !== [row.r, row.g, row.b][index])) throw new Error(`alpha mismatch: ${actual}`);
}
console.log(`${alpha.length} ordered alpha rows agree with canvas`);
