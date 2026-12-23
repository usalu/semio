/** 🧪️ Independent fold of the portable open-slot tick chain `🧫️fixtures/🌊️open-slots.json`, and its admission by the fill tick JSON schema. */
import { expect, test } from "bun:test";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🌊️open-slots.json";

type Tick = { revision: number; base?: number; delta: boolean; assignments: Record<string, string | null>; removed?: string[]; open?: Record<string, { count: number; tiles: string[] }>; activity?: Record<string, unknown> };

test("open slots follow the delta chain", () => {
  let revision = 0;
  const cells = new Map<string, string>();
  let open = new Map<string, { count: number; tiles: string[] }>();
  let undone: unknown = [];
  const admitted = (fixture.ticks as unknown as Tick[]).map((tick) => {
    if (tick.delta && tick.base !== revision) return false;
    if (!tick.delta) (cells.clear(), (open = new Map(Object.entries(tick.open ?? {}))));
    for (const slot of tick.removed ?? []) cells.delete(slot);
    for (const [slot, tile] of Object.entries(tick.assignments)) if (tile) (open.delete(slot), cells.set(slot, tile));
    if (tick.delta) for (const [slot, value] of Object.entries(tick.open ?? {})) (cells.delete(slot), open.set(slot, value));
    revision = tick.revision;
    undone = tick.activity?.undone ?? [];
    return true;
  });
  expect(admitted).toEqual(fixture.admitted);
  expect({ revision, cells: Object.fromEntries(cells), open: Object.fromEntries(open), undone }).toEqual({ revision: fixture.after.revision, cells: fixture.after.cells, open: fixture.after.open, undone: fixture.after.activity.undone });
});

test("every tick stays inside the declared schema fields", () => {
  for (const tick of fixture.ticks) for (const key of Object.keys(tick)) expect(Object.keys(schema.properties)).toContain(key);
});
