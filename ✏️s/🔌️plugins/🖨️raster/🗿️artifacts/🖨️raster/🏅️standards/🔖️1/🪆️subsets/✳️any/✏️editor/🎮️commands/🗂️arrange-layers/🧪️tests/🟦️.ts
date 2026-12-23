/** 🧪️ The arrangement vectors against the TypeScript planner, with d3-hierarchy as the independent tree oracle. */
import { describe, expect, test } from "bun:test";
import { hierarchy } from "d3-hierarchy";
import { arrangeLayers, ungroupChanges, type Arrangement, type LayerNode } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Row = { name: string; outline?: string; arrangement: string; selection: string[]; target?: string; position?: string; expected?: string; selected?: string[]; code?: string };

const parse = (outline: string): LayerNode[] => {
  const stack: LayerNode[][] = [[]];
  for (const [token, lock, id, open] of outline.matchAll(/(!?)([^\s[\]!]+)(\[?)|\]/gu)) {
    if (token === "]") stack.pop();
    else {
      const layer: LayerNode = { id: id!, locked: lock === "!", ...(open ? { children: [] } : {}) };
      stack.at(-1)!.push(layer);
      if (open) stack.push(layer.children!);
    }
  }
  return stack[0]!;
};
const print = (layers: LayerNode[]): string => layers.map((layer) => `${layer.locked ? "!" : ""}${layer.id}${layer.children ? `[${print(layer.children)}]` : ""}`).join(" ");
const tree = (layers: LayerNode[]) => hierarchy<LayerNode>({ id: "", locked: false, children: layers }, (node) => node.children);
const paint = (layers: LayerNode[]): string[] => tree(layers).leaves().map((node) => node.data.id);
const members = (layers: LayerNode[]): string[] => tree(layers).descendants().slice(1).map((node) => node.data.id).sort();
const run = (row: Row) =>
  arrangeLayers(parse(row.outline ?? fixture.outline), row.selection, row.arrangement as Arrangement, row.target === undefined ? undefined : { target: row.target, position: row.position! });

describe("layer arrangement", () => {
  for (const row of fixture.cases as Row[])
    test(row.name, () => {
      const result = run(row);
      expect(print(result.layers)).toBe(row.expected!);
      if (row.selected) expect(result.selected).toEqual(row.selected);
      const before = parse(row.outline ?? fixture.outline);
      const after = parse(row.expected!);
      const dissolved = row.arrangement === "ungroup" ? row.selection : [];
      const born = row.arrangement === "group" ? ["G"] : [];
      expect(members(after)).toEqual([...members(before).filter((id) => !dissolved.includes(id)), ...born].sort());
    });
  test("ungroup keeps the compositing order of every leaf", () => {
    const row = (fixture.cases as Row[]).find((candidate) => candidate.name === "ungroup releases the children in place")!;
    expect(paint(run(row).layers)).toEqual(paint(parse(fixture.outline)));
  });
  for (const row of fixture.notices)
    test(row.name, () => {
      const [group] = parse("g[c1 c2]");
      const [first, ...rest] = group!.children!;
      expect(ungroupChanges([{ ...group!, ...row.group, children: [{ ...first!, ...row.child }, ...rest] }], ["g"])).toEqual(row.changes as never);
    });
  for (const row of fixture.errors as Row[])
    test(row.name, () => expect(() => run(row)).toThrow(row.code!));
});
