/** 📨️ The React pane's host-event forwarding (`windowHostEventHandlersV1` in `🏛️ShellHost/🟦️.tsx`): a pane that loses
 * focus to something outside it forwards `hostEvent{windowId, kind: "blur"}`, focus moving within it forwards nothing, the
 * implicit capture release after the pane's own `pointerup` is no loss, and a capture taken away or a cancelled pointer
 * forwards `captureLost` — the React half of the runtime's typed host events (the wgpu half is
 * `a_pane_losing_the_activation_is_blurred_once`). The DOM (happy-dom) supplies the events and the containment test. */

import { describe, expect, it } from "vitest";
import cases from "./focus.cases.json" with { type: "json" };
import { HOST_EVENT_ACTION_ID } from "@semio-tech/framework";
import { windowHostEventHandlersV1 } from "../../🧱️elements/🏛️ShellHost/🟦️.tsx";

type Forwarded = { readonly controllerId: string; readonly action: string; readonly args?: unknown };

function pane(windowId: string) {
  const forwarded: Forwarded[] = [];
  const handlers = windowHostEventHandlersV1("s.test@1/*#editor", windowId, (action) => void forwarded.push(action as Forwarded));
  const root = document.createElement("div");
  const inner = document.createElement("button");
  root.append(inner);
  const outside = document.createElement("button");
  document.body.append(root, outside);
  const focus = (relatedTarget: EventTarget | null) => handlers.onBlur?.({ currentTarget: root, relatedTarget } as never);
  const pointer = (name: "onPointerUpCapture" | "onPointerCancelCapture" | "onLostPointerCapture", pointerId: number) => handlers[name]?.({ pointerId } as never);
  return { forwarded, focus, pointer, root, inner, outside };
}

describe("📨️ window host events", () => {
  it("forwards a blur only when focus leaves the pane", () => {
    const { forwarded, focus, inner, outside } = pane("overview");
    focus(inner);
    expect(forwarded).toEqual([]);
    focus(outside);
    focus(null);
    expect(forwarded).toEqual([
      { controllerId: "s.test@1/*#editor", action: HOST_EVENT_ACTION_ID, args: { windowId: "overview", kind: "blur" } },
      { controllerId: "s.test@1/*#editor", action: HOST_EVENT_ACTION_ID, args: { windowId: "overview", kind: "blur" } },
    ]);
  });

  it("keeps focus within the originating portaled menu, but not another pane or an external target", () => {
    const { forwarded, focus, root, outside } = pane("overview");
    root.dataset.windowFocusOwner = "owner-a";
    const menu = document.createElement("div");
    menu.dataset.windowFocusOwner = "owner-a";
    const row = document.createElement("button");
    menu.append(row);
    document.body.append(menu);
    for (const test of cases.cases) {
      menu.dataset.windowFocusOwner = test.target === "other-pane-menu" ? "owner-b" : "owner-a";
      const target = test.target === "same-pane" ? root.firstChild : test.target === "outside" ? outside : test.target === "none" ? null : row;
      const count = forwarded.length;
      focus(target);
      expect(forwarded.length - count, test.target).toBe(Number(test.blur));
    }
    menu.remove();
  });

  it("forwards a lost capture unless the pane's own pointerup released it", () => {
    const { forwarded, pointer } = pane("detail");
    pointer("onPointerUpCapture", 1);
    pointer("onLostPointerCapture", 1);
    expect(forwarded).toEqual([]);
    pointer("onLostPointerCapture", 2);
    pointer("onPointerCancelCapture", 3);
    pointer("onLostPointerCapture", 3);
    expect(forwarded.map((action) => action.args)).toEqual([
      { windowId: "detail", kind: "captureLost" },
      { windowId: "detail", kind: "captureLost" },
    ]);
  });
});
