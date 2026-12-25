import { expect, test } from "bun:test";
import { askSurfaceAnewV1, FRAMEWORK_SURFACE_CONTROLLER_ID, renderFaultNodeV1, renderFaultOfV1, takeSurfaceAnewV1 } from "./render-fault.ts";
import cases from "./render-fault-cases.json" with { type: "json" };

test("a render fault names its surface and reason", () => {
  for (const row of cases.messages) {
    const fault = renderFaultOfV1(row.message);
    expect(fault?.surfaceId ?? null).toBe(row.surfaceId);
    if (fault) expect(fault.reason).toBe(row.reason!);
  }
});

test("the notice says so in the language of the window, with the reason and how to try again", () => {
  for (const row of cases.notices) {
    const node = renderFaultNodeV1(row.locale, "Credits", "bim-edit-world");
    expect(node.children.slice(0, 2).map((child) => (child.component as { value: string }).value)).toEqual([row.title, "Credits"]);
    expect(node.children.slice(2).map((child) => (child.component as { label: string }).label)).toEqual([row.retry]);
    expect(node.children[2]!.bindings).toEqual([{ trigger: "activate", action: { scope: FRAMEWORK_SURFACE_CONTROLLER_ID, name: "retry", version: 1 }, args: { body: "bim-edit-world" }, capability: null }]);
  }
});

test("after two failures in a row the notice also offers to reload", () => {
  for (const row of cases.notices) {
    const node = renderFaultNodeV1(row.locale, "Credits", "bim-edit-world", 2);
    expect(node.children.slice(2).map((child) => (child.component as { label: string }).label)).toEqual([row.retry, row.reload]);
  }
});

test("a surface asked anew is answered once", () => {
  askSurfaceAnewV1("bim-edit-plan");
  expect(takeSurfaceAnewV1("bim-edit-plan")).toBe(true);
  expect(takeSurfaceAnewV1("bim-edit-plan")).toBe(false);
});
