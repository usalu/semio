/** 🧪️ Which window a tool run start addresses (`🧫️fixtures/🔣️start-window.json`); lodash's stable ordering is the
 * third-party oracle for the declared-window choice. */
import sortBy from "lodash/sortBy";
import keyBy from "lodash/keyBy";
import { describe, expect, it } from "vitest";
import chords from "../../🧫️fixtures/run-chord.json";
import { toolRunStartArgsV1 } from "../../../../🏛️ShellHost/⌨️window-scope/🟦️.ts";
import cases from "../../🧫️fixtures/🔣️start-window.json";
import { toolRunStartWindowV1, type ToolRunStartV1 } from "../../🟦️.ts";

type Case = Omit<ToolRunStartV1, "held"> & { readonly name: string; readonly held: Readonly<Record<string, string | undefined>>; readonly expected: string | null };

describe("🪟️ tool run start window", () => {
  it.each(cases as readonly Case[])("$name", ({ held, expected, ...start }) => {
    const memory = new Map(Object.entries(held).filter((pair): pair is [string, string] => pair[1] !== undefined));
    expect(toolRunStartWindowV1({ ...start, held: memory })).toBe(expected);
    if (start.app.utilities?.length) {
      const owner = keyBy(start.windows, "id")[start.requested ?? ""];
      const kind = owner && keyBy(start.app.windowKinds, "id")[owner.windowKindId];
      const utility = start.toolId ?? start.activeUtilityId;
      expect(typeof utility === "string" && kind?.utilities?.includes(utility) ? owner?.id : null).toBe(expected);
      expect(Object.fromEntries(memory)).toEqual(held);
      return;
    }
    const run = start.app.tools?.find((tool) => tool.id === (start.toolId ?? start.activeToolId ?? "fill"))?.run;
    if (!run || run.mutating) return;
    const kinds = run.windows ?? [];
    const kept = start.chosen && start.windows.some((window) => window.id === start.requested && window.windowKindId === kinds[0]) ? start.requested : held.fill;
    const ranked = sortBy(start.windows.filter(window => kinds.includes(window.windowKindId)), [
      (window: ToolRunStartV1["windows"][number]) => window.id !== kept,
      (window: ToolRunStartV1["windows"][number]) => kinds.indexOf(window.windowKindId),
      (window: ToolRunStartV1["windows"][number]) => window.id !== start.requested,
    ]);
    expect(ranked[0]?.id ?? start.requested).toBe(expected);
  });

  it("sends every later start of the program's tool to the same window", () => {
    const [first] = cases as readonly Case[];
    const held = new Map<string, string>();
    const targets = first!.windows.map((window) => toolRunStartWindowV1({ ...first!, requested: window.id, held }));
    expect(new Set(targets)).toEqual(new Set(["preview"]));
  });
});

it.each(chords)("⌨️ $name", ({ active, allowed, bound, tools: ids, armed, expected }) => {
  const tools = ids.map(id => ({ id, run: {} }));
  const utilities = [{ id: "brush", run: {} }, { id: "camera" }];
  const args = { count: 2, ...(bound ? { toolId: bound } : {}) };
  const lookup = keyBy(utilities.filter(entry => entry.run && allowed.some(id => id === entry.id)), "id");
  const mode = keyBy(tools, "id");
  expect(bound ?? (active && lookup[active]?.id) ?? (armed && mode[armed]?.id) ?? (ids.length === 1 ? ids[0] : null)).toBe(expected);
  expect(toolRunStartArgsV1({ actionId: "toolRunStart", args, tools, utilities, allowed, activeUtilityId: active, activeToolId: armed })).toEqual(expected === null ? null : { count: 2, toolId: expected });
});
