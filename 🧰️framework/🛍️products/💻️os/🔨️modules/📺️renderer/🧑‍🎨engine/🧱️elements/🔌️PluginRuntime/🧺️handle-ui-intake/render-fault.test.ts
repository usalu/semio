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

test("an exceeded capacity is said in words, never as internal numbers", () => {
  const reason = (locale: string, message: string) => (renderFaultNodeV1(locale, message, "bim-edit-world").children[1]!.component as { value: string }).value;
  for (const message of [cases.messages[0]!.reason!, cases.messages[1]!.reason!, "ui.fixed-capacity: fixed UI admission failed at ui-document.nodes (128)"]) {
    expect(reason("en", message)).toBe("It holds more content than one view can show.");
    expect(reason("de", message)).toBe("Sie enthält mehr, als eine Ansicht anzeigen kann.");
  }
  expect(reason("en", cases.messages[2]!.reason!)).toBe(cases.messages[2]!.reason!);
});
