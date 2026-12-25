/** 🧪️ Oracle for `🧫️fixtures/▶️solve-window.json`: a run starts on the dispatching or focused preview, else the first preview, else that window itself. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/▶️solve-window.json";
import Ajv from "ajv";
import graphTargets from "../🧫️fixtures/🎯️graph-targets.json";
import { Database } from "bun:sqlite";
import rectangles from "../🧫️fixtures/🔲️rectangle.json";

test("the run window of a solve", () => {
  for (const row of fixture.cases as { windowId?: string; focusedWindowId?: string; previews?: string[]; expected: string | null }[]) {
    const dispatching = row.windowId ?? row.focusedWindowId ?? null;
    const preview = row.previews?.find((id) => id === dispatching) ?? row.previews?.[0];
    expect(preview ?? dispatching, JSON.stringify(row)).toBe(row.expected);
  }
});

const domainName = { type: "string", minLength: 1 };
const validDomain = new Ajv({ strict: true }).compile({ type: "object", additionalProperties: false, required: ["id", "nodeTargetPrefix", "edgeTargetPrefix", "handleTargetPrefix"], properties: { id: domainName, nodeTargetPrefix: domainName, edgeTargetPrefix: domainName, handleTargetPrefix: domainName } });

test("the interaction domain is closed and no prefix is empty", () => {
  expect(validDomain(graphTargets.domain)).toBe(true);
  expect(validDomain({ ...graphTargets.domain, nodeTargetPrefix: "" })).toBe(false);
});

test("a prefix and a record id name a selection target", () => {
  const { slots } = graphTargets.board;
  const records = (letter: string, from: number) => Array.from({ length: slots - from }, (_, index) => `${letter}${String(index + from).padStart(3, "0")}`);
  const targets = new Set([...records("s", 0).map((id) => graphTargets.domain.nodeTargetPrefix + id), ...records("e", 1).map((id) => graphTargets.domain.edgeTargetPrefix + id)]);
  for (const target of graphTargets.targets) expect(targets.has(target), target).toBe(true);
});

test("a rectangle picks the slots it touches, as SQLite reads the same rule", () => {
  const database = new Database(":memory:");
  database.run("CREATE TABLE slot (id TEXT, x REAL, y REAL, width REAL, height REAL)");
  for (const slot of rectangles.slots) database.run("INSERT INTO slot VALUES (?, ?, ?, ?, ?)", [slot.id, slot.x, slot.y, slot.width, slot.height]);
  const touched = database.query("SELECT id FROM slot WHERE x <= max(?1, ?3) AND x + width >= min(?1, ?3) AND y <= max(?2, ?4) AND y + height >= min(?2, ?4) ORDER BY rowid");
  for (const row of rectangles.cases) expect((touched.all(row.from[0]!, row.from[1]!, row.to[0]!, row.to[1]!) as { id: string }[]).map((slot) => slot.id), JSON.stringify(row)).toEqual(row.picked);
});
