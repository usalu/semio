/** 🧪️ Which window a tool run start addresses (`🧫️fixtures/🔣️start-window.json`); lodash's stable ordering is the
 * third-party oracle for the declared-window choice. */
import { sortBy } from "lodash-es";
import { describe, expect, it } from "vitest";
import cases from "../../🧫️fixtures/🔣️start-window.json";
import { toolRunStartWindowV1, type ToolRunStartV1 } from "../../🟦️.ts";

type Case = Omit<ToolRunStartV1, "held"> & { readonly name: string; readonly held: Record<string, string>; readonly expected: string };

describe("🪟️ tool run start window", () => {
  it.each(cases as readonly Case[])("$name", ({ held, expected, ...start }) => {
    const memory = new Map(Object.entries(held));
    expect(toolRunStartWindowV1({ ...start, held: memory })).toBe(expected);
    const run = start.app.tools?.find((tool) => tool.id === (start.toolId ?? start.activeToolId ?? "fill"))?.run;
    if (!run || run.mutating) return;
    const kinds = run.windows ?? [];
    const kept = start.chosen && start.windows.some((window) => window.id === start.requested && window.windowKindId === kinds[0]) ? start.requested : held.fill;
    const ranked = sortBy(start.windows.filter((window) => window.id === kept || kinds.includes(window.windowKindId)), [(window) => window.id !== kept, (window) => kinds.indexOf(window.windowKindId), (window) => window.id !== start.requested]);
    expect(ranked[0]?.id ?? start.requested).toBe(expected);
  });

  it("sends every later start of the program's tool to the same window", () => {
    const [first] = cases as readonly Case[];
    const held = new Map<string, string>();
    const targets = first!.windows.map((window) => toolRunStartWindowV1({ ...first!, requested: window.id, held }));
    expect(new Set(targets)).toEqual(new Set(["preview"]));
  });
});
