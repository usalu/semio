/** 🪪️ A stack that holds a surface keeps one element whether or not a framed row stands beside it, so the surface's canvas is never remounted. */
// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { containerIsRow } from "../../🧱️node-tree/🟦️.tsx";

type Row = Parameters<typeof containerIsRow>[1];
const container = (children: readonly number[], role = "plain") => ({ component: { type: "container", role }, layout: { kind: "stack" }, children, bindings: [] }) as unknown as Row;
const surface = { component: { type: "surface" }, layout: { kind: "leaf" } } as unknown as Row;
const button = { component: { type: "button" }, layout: { kind: "leaf" } } as unknown as Row;
const state = { nodes: new Map<number, Row>([[1, surface], [2, container([3], "group")], [3, button]]) } as unknown as Parameters<typeof containerIsRow>[0];

describe("stack with a surface", () => {
  it("is never a shared-border row, idle or beside progress controls", () => {
    expect(containerIsRow(state, container([1]))).toBe(false);
    expect(containerIsRow(state, container([2, 1]))).toBe(false);
  });

  it("stays a row for framed controls without a surface", () => {
    expect(containerIsRow(state, container([2]))).toBe(true);
    expect(containerIsRow(state, container([3]))).toBe(true);
  });
});
