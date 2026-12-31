import { isDeepStrictEqual } from "node:util";

/** 🧱 Verifies that every original native wall retains its id and axis across an upgrade. */
export function sameUpgradeWallsV1(before, after, allowExtra = false) {
  const valid = value => value && typeof value === "object" && !Array.isArray(value);
  if (!valid(before?.walls) || !valid(after?.walls)) return false;
  const ids = Object.keys(before.walls);
  const line = wall => { const axis = wall?.axis?.Line; return [axis?.start?.x, axis?.start?.y, axis?.end?.x, axis?.end?.y].every(Number.isFinite); };
  if (!ids.length || !ids.some(id => line(before.walls[id])) || (!allowExtra && Object.keys(after.walls).length !== ids.length)) return false;
  return ids.every(id => Object.hasOwn(after.walls, id) && valid(before.walls[id]?.axis) &&
    valid(after.walls[id]?.axis) && Object.keys(before.walls[id].axis).length > 0 && isDeepStrictEqual(before.walls[id].axis, after.walls[id].axis));
}

/** 🧾 Keeps the completed language verdict for the two-cohort proof. */
export function appendUpgradeResultV1(results, language, asset, checks) {
  results.push({ language, asset, checks });
}
