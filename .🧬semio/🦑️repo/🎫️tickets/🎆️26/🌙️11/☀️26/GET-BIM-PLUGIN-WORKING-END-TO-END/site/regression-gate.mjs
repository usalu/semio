import { isDeepStrictEqual } from "node:util";

const positiveInteger = value => Number.isSafeInteger(value) && value > 0;
const observed = value => Number.isFinite(value) && value >= 0;
const offset = value => typeof value === "number" && Number.isFinite(value) && Math.abs(value - 0.35) < 1e-9;
const axes = value => Array.isArray(value) && value.length === 20 && value.every(row => Array.isArray(row) && typeof row[0] === "string" && row[1] != null) && new Set(value.map(row => row[0])).size === 20;

export function manyFailures(result) {
  const failures = [], walls = Array.isArray(result.events) ? result.events.filter(event => event?.what === "wall") : [];
  if ("stopped" in result) failures.push("run stopped: " + result.stopped);
  if (!positiveInteger(result.base_walls)) failures.push("missing base wall count");
  if (walls.length !== 20 || walls.some((event, index) => event.number !== index || !observed(event.at))) failures.push("twenty wall inputs not recorded");
  if (result.live?.walls !== result.base_walls + 20 || result.live?.added !== 20 || !axes(result.live?.axes)) failures.push("live model does not contain twenty added walls");
  if (!Array.isArray(result.drawn) || result.drawn.length !== 20 || walls.length !== 20 || result.drawn.some((at, index) => !observed(at) || at < walls[index].at)) failures.push("all twenty walls were not observed in the plan after input");
  const world = Array.isArray(result.world) ? result.world : [];
  const revisions = world.filter(row => Array.isArray(row) && typeof row[1] === "string" && row[1]).map(row => row[1]);
  if (new Set(revisions).size < 2 || !world.some(row => Array.isArray(row) && observed(row[0]) && row[0] >= walls.at(-1)?.at && row[1] && row[1] !== revisions[0])) failures.push("3D geometry did not show a revision change after the edits");
  if (result.reload?.walls !== result.base_walls + 20 || result.reload?.added !== 20 || result.reload?.counted !== result.base_walls + 20 || !axes(result.reload?.axes)) failures.push("reloaded model or displayed count differs");
  if (axes(result.live?.axes) && axes(result.reload?.axes)) {
    const sorted = rows => [...rows].sort((a, b) => a[0].localeCompare(b[0]));
    if (!isDeepStrictEqual(sorted(result.live.axes), sorted(result.reload.axes))) failures.push("added wall identities or geometry changed on reload");
  }
  return failures;
}

export function largeFailures(result) {
  const failures = [];
  if ("stopped" in result) failures.push("run stopped: " + result.stopped);
  if (!positiveInteger(result.copies) || !positiveInteger(result.walls)) failures.push("missing input wall count");
  if (!observed(result.wallsAt)) failures.push("expected imported wall count not observed");
  if (!observed(result.world3dAt)) failures.push("3D geometry revision not observed");
  if (result.moreWall?.walls !== result.walls + 1) failures.push("additional wall count not observed");
  const values = ["0.1", "0.2", "0.35"];
  if (!Array.isArray(result.typed) || result.typed.length !== values.length || result.typed.some((row, index) => !row || row.value !== values[index] || Number(row.shown) !== Number(values[index]))) failures.push("typed values were not shown");
  for (const [label, model] of [["exported", result.stored], ["reloaded", result.reload]]) {
    if (model?.walls !== result.walls + 1 || !Array.isArray(model.added) || model.added.length !== 1 || !offset(model.added[0])) failures.push(label + " model does not contain the edited wall");
  }
  if (result.reload?.counted !== result.walls + 1) failures.push("reloaded wall count not observed");
  return failures;
}
