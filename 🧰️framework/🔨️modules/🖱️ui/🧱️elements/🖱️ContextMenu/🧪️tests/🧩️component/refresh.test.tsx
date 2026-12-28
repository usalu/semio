import * as React from "react";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import frames from "./surfaces.json";
import { ContextMenuChrome, ContextMenuWingFrame, MenuSurfaceContext } from "../../🥣️chrome/🟦️.tsx";
import { ContextMenuController } from "../../🟦️.tsx";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
import scenarios from "./refresh.json";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it.each(scenarios)("keeps menu actions owned during $name", scenario => {
  const calls: string[] = [];
  const menu = (order: string[], disabled = false) => <>
    <button>Outside</button>
    <ContextMenuController open position={{ x: 10, y: 10 }} onOpenChange={() => undefined} title={uiDataLabel("Actions")}
      items={order.map(id => ({
        id, label: uiDataLabel(id), disabled: disabled && id === "edit",
        children: [{ id: "apply", label: uiDataLabel("Apply"), onSelect: () => { calls.push(id + ".apply"); } }],
      }))} />
  </>;
  const view = render(menu(["edit", "other"], scenario.initiallyDisabled));
  const key = (key: string) => fireEvent.keyDown(document.activeElement!, { key });
  key("Home");
  key("ArrowRight");
  const outside = view.getByRole("button");
  if (scenario.outside) outside.focus();
  view.rerender(menu(scenario.order, scenario.disabled));
  if (scenario.outside) expect(document.activeElement).toBe(outside);
  if (scenario.disabled) {
    expect(view.getByRole("menuitem", { name: /edit/ }).getAttribute("aria-expanded")).toBe("false");
    expect(view.queryByRole("menuitem", { name: /Apply/ })).toBeNull();
  }
  key("Enter");
  expect(calls).toEqual(scenario.expected);
});

it("keeps a disabled branch closed after the pointer rests on its label", () => {
  vi.useFakeTimers();
  const view = render(<ContextMenuController open position={{ x: 10, y: 10 }} onOpenChange={() => undefined} title={uiDataLabel("Actions")}
    items={[{ id: "edit", label: uiDataLabel("Edit"), disabled: true, children: [{ id: "apply", label: uiDataLabel("Apply") }] }]} />);
  fireEvent.pointerEnter(view.getByRole("menuitem"));
  act(() => vi.advanceTimersByTime(250));
  expect(view.queryByRole("menuitem", { name: /Apply/ })).toBeNull();
});

it("balances preview calls when keyboard navigation replaces a pending pointer selection", () => {
  vi.useFakeTimers();
  const events: string[] = [];
  const row = (id: string) => ({ id, label: uiDataLabel(id), onHover: () => { events.push(id); }, onHoverEnd: () => { events.push("-" + id); } });
  const view = render(<ContextMenuController open position={{ x: 10, y: 10 }} onOpenChange={() => undefined} title={uiDataLabel("Actions")}
    items={[row("first"), { ...row("parent"), children: [row("child")] }, row("last")]} />);
  const first = view.getByRole("menuitem", { name: /first/ });
  fireEvent.pointerEnter(first);
  fireEvent.pointerLeave(first);
  fireEvent.pointerEnter(view.getByRole("menuitem", { name: /parent/ }));
  fireEvent.keyDown(document.activeElement!, { key: "End" });
  act(() => vi.advanceTimersByTime(250));
  expect.soft(document.activeElement?.id).toBe("last");
  view.unmount();
  expect(events).toEqual(["first", "-first", "parent", "-parent", "last", "-last"]);
});

it("ignores pointer boundaries caused by keyboard scrolling until the pointer moves", () => {
  const events: string[] = [];
  const view = render(<ContextMenuController open position={{ x: 10, y: 10 }} onOpenChange={() => undefined} title={uiDataLabel("Actions")}
    items={["first", "last"].map(id => ({
      id, label: uiDataLabel(id),
      onHover: () => { events.push(id); },
      onHoverEnd: () => { events.push("-" + id); },
    }))} />);
  const [first, last] = view.getAllByRole("menuitem");
  fireEvent.keyDown(view.getByRole("menu"), { key: "End" });
  fireEvent.pointerLeave(last!);
  fireEvent.pointerEnter(first!);
  expect.soft(document.activeElement).toBe(last);
  expect.soft(events).toEqual(["last"]);
  fireEvent.pointerMove(first!, { clientX: 18, clientY: 7 });
  expect(document.activeElement).toBe(first);
  expect(events).toEqual(["last", "-last", "first"]);
});

it("keeps a submenu closed when an explicit click cancels its pending hover", () => {
  vi.useFakeTimers();
  const view = render(<ContextMenuController open position={{ x: 10, y: 10 }} onOpenChange={() => undefined} title={uiDataLabel("Actions")}
    items={[{ id: "edit", label: uiDataLabel("Edit"), children: [{ id: "apply", label: uiDataLabel("Apply") }] }]} />);
  const parent = view.getByRole("menuitem");
  fireEvent.pointerEnter(parent);
  fireEvent.click(parent);
  expect(parent.getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(parent);
  expect(parent.getAttribute("aria-expanded")).toBe("false");
  act(() => vi.advanceTimersByTime(250));
  expect(parent.getAttribute("aria-expanded")).toBe("false");
});

it.each(frames)("provides the actual nested menu surface for $frame", ({ frame, slot }) => {
  const forwarded = React.createRef<HTMLDivElement>();
  const Probe = () => {
    const surface = React.useContext(MenuSurfaceContext);
    return <button onClick={event => { event.currentTarget.dataset.owns = String(Boolean(surface?.ref.current?.contains(event.currentTarget))); }}>Probe</button>;
  };
  const child = frame === "root" ? <ContextMenuChrome icon="list" ref={forwarded}><Probe /></ContextMenuChrome> : <ContextMenuWingFrame parentKey="edit" ref={forwarded}><Probe /></ContextMenuWingFrame>;
  const view = render(<MenuSurfaceContext.Provider value={{ id: "editor", ref: React.createRef<HTMLElement>() }}>{child}</MenuSurfaceContext.Provider>);
  expect(forwarded.current?.dataset.slot).toBe(slot);
  const button = view.getByRole("button");
  fireEvent.click(button);
  expect(button.dataset.owns).toBe("true");
  expect(forwarded.current?.dataset.windowFocusOwner).toBe("editor");
  view.unmount();
  expect(forwarded.current).toBeNull();
});
