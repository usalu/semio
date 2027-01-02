/** 🔖️ Entity ids reach every instance that draws them, in the chrome and under a live gumball drag. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { worldHoveredInstanceIds, worldInstanceAliases, worldInstanceByIdV1, worldInstanceIdSet } from "../../🧱️instance-layers/🔖️instance-aliases/🟦️.ts";
import { createWorldInstanceChromeStore } from "../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts";
import fixture from "../../🧫️fixtures/🔖️instance-aliases.json";

const aliases = worldInstanceAliases(fixture.instances);

test("ids resolve to instance ids", () => {
  for (const { ids, expected } of fixture.cases) expect([...worldInstanceIdSet(aliases, ids)]).toEqual(expected);
});

test("hover resolves entities and leaves a lone instance to the single hovered id", () => {
  for (const { hoveredIds, hoveredId, expected } of fixture.hover) {
    const resolved = worldHoveredInstanceIds(aliases, hoveredIds, hoveredId);
    expect(resolved && [...resolved]).toEqual(expected);
  }
});

test("the chrome store paints every primitive of a selected node", () => {
  const store = createWorldInstanceChromeStore();
  store.setSnapshot({ selectedIds: worldInstanceIdSet(aliases, ["node-0"]), hoveredId: "node-1", hoveredIds: worldHoveredInstanceIds(aliases, null, "node-1"), hoveredKindId: null, previewInstanceIds: null });
  expect(["node-0-0", "node-0-1", "node-1-0"].map((id) => [store.isSelected(id), store.isHovered(id)])).toEqual([[true, false], [true, false], [false, true]]);
});

test("selection in the chrome agrees with independently resolved draw owners", () => {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE draw(id TEXT, target TEXT); CREATE TABLE selected(id TEXT PRIMARY KEY)");
  const draw = db.prepare("INSERT INTO draw VALUES (?, ?)");
  const select = db.prepare("INSERT INTO selected VALUES (?)");
  const oracle = db.prepare<{ id: string }, []>("SELECT draw.id FROM draw WHERE EXISTS (SELECT 1 FROM selected WHERE selected.id IN (draw.id, draw.target)) ORDER BY draw.id");
  for (const instance of fixture.instances) draw.run(instance.id, instance.interactionId ?? null);
  const store = createWorldInstanceChromeStore();
  for (const row of fixture.cases) {
    db.exec("DELETE FROM selected");
    for (const id of row.ids) select.run(id);
    const selectedIds = worldInstanceIdSet(aliases, row.ids);
    store.setSnapshot({ selectedIds, hoveredId: null, hoveredIds: null, hoveredKindId: null, previewInstanceIds: null });
    const expected = oracle.all().map(row => row.id);
    expect(fixture.instances.filter(instance => selectedIds.has(instance.id)).map(instance => instance.id).sort()).toEqual(expected);
    expect(fixture.instances.filter(instance => store.isSelected(instance.id)).map(instance => instance.id).sort()).toEqual(expected);
  }
});

test("resolves a large selection once for all draw membership lookups", () => {
  const values = Array.from({ length: fixture.lookupCount }, (_, index) => `picked:${index}`);
  let visits = 0;
  function* selected() {
    for (const value of values) {
      visits++;
      yield value;
    }
  }
  const picked = worldInstanceIdSet(aliases, selected());
  expect(values.every(value => picked.has(value))).toBe(true);
  expect(visits).toBe(fixture.lookupCount);
});

test("group previews index each exact instance once for a large selection", () => {
  const { count, selected, duplicate, absent, aliased } = fixture.exactRoster;
  let visited = 0;
  const records = Array.from({ length: count }, (_, index) => {
    const value = "part-" + index;
    return {
      get id() { visited++; return value; },
      label: String(index),
      ...(index === 0 ? { interactionId: aliased } : {}),
    };
  });
  const roster = Object.freeze([...records, { id: duplicate, label: "later" }]);
  const ids = Array.from({ length: selected }, (_, index) => "part-" + (count - 1 - index));
  expect(ids.map(id => worldInstanceByIdV1(roster, id)?.label)).toEqual(ids.map(id => id.slice(5)));
  expect(ids.map(id => worldInstanceByIdV1(roster, id)?.label)).toHaveLength(selected);
  expect(visited).toBe(count);
  expect(worldInstanceByIdV1(roster, absent)).toBeUndefined();
  expect(worldInstanceByIdV1(roster, aliased)).toBeUndefined();

  using db = new Database(":memory:");
  db.exec("CREATE TABLE draw(id TEXT, label TEXT)");
  const insert = db.prepare("INSERT INTO draw VALUES (?, ?)");
  insert.run(duplicate, String(count - 1));
  insert.run(duplicate, "later");
  const byId = db.prepare<{ label: string }, [string]>("SELECT label FROM draw WHERE id = ? ORDER BY rowid LIMIT 1");
  expect(worldInstanceByIdV1(roster, duplicate)?.label).toBe(byId.get(duplicate)?.label);
  const updated = Object.freeze([{ id: duplicate, label: "changed" }, ...roster]);
  expect(worldInstanceByIdV1(updated, duplicate)?.label).toBe("changed");
  expect(worldInstanceByIdV1(roster, duplicate)?.label).toBe(String(count - 1));
});
