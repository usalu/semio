/** ↕️ The neutral layer order vectors, re-derived with lodash. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import lodash from "lodash";
import { it } from "vitest";

type Case = { order: string[]; layerId: string; direction: string; hidden: string[]; stored: string[] | null };

const { findLast, intersection, isEqual, uniq, without } = lodash;
const here = fileURLToPath(new URL(".", import.meta.url));
const fixture = JSON.parse(readFileSync(`${here}/../🧫️fixtures/↕️layer-order/🔣️.json`, "utf8")) as { declared: string[]; cases: Case[] };

const moved = ({ order, layerId, direction, hidden }: Case): string[] | null => {
  const full = uniq([...intersection(order, fixture.declared), ...fixture.declared]);
  const from = full.indexOf(layerId);
  if (from < 0 || (direction !== "up" && direction !== "down")) return null;
  const shown = (id: string) => !hidden.includes(id);
  const target = direction === "up" ? full.slice(from + 1).find(shown) : findLast(full.slice(0, from), shown);
  if (target === undefined) return null;
  const rest = without(full, layerId);
  rest.splice(full.indexOf(target), 0, layerId);
  return isEqual(rest, fixture.declared) ? [] : rest;
};

it("moves layers like lodash does over the neutral vectors", () => {
  for (const row of fixture.cases) assert.deepEqual(moved(row), row.stored, JSON.stringify(row));
});
