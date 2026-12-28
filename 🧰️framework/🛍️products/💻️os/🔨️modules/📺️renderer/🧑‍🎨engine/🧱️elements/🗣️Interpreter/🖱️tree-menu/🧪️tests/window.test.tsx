// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import type { ContextMenuItemSpec, UiNodeRecord } from "@semio-tech/framework";
import { WindowInstanceIdContext } from "../../🌉️scene-host-contract/🟦️.ts";
import type { UiInterpreterContext } from "../../🧷️interpreter-context/🟦️.ts";
import { useWindowSurfaceMenuV1, type SurfaceContextMenuResult } from "../../🖱️surface-menu/🟦️.ts";
import { useTreeRowContextMenu } from "../🟦️.tsx";
import row from "./window.json";

afterEach(cleanup);

function mount() {
  const waiting: ((value: ContextMenuItemSpec[]) => void)[] = [];
  const requestContextMenu = vi.fn(() => new Promise<ContextMenuItemSpec[]>(resolve => waiting.push(resolve)));
  const onAction = vi.fn();
  const nodes = new Map<string, UiNodeRecord>();
  const context = { onAction, requestContextMenu, store: { getState: () => ({ surface: row.surface, nodes }) } } as unknown as UiInterpreterContext;
  function Tree() {
    const { menu, ...handlers } = useTreeRowContextMenu(context, () => nodes, null, []);
    return <div {...handlers}><div id={row.item} role="treeitem" tabIndex={0}>{row.item}</div>{menu}</div>;
  }
  const replace = (scope: string) => nodes.set(row.item, { key: row.item, component: { type: "treeItem", target: { scope } } } as UiNodeRecord);
  replace(row.controller);
  const view = render(<WindowInstanceIdContext.Provider value={row.window}><Tree /></WindowInstanceIdContext.Provider>);
  const target = view.getByRole("treeitem");
  const open = async () => { await act(async () => { fireEvent.keyDown(target, { key: "F10", shiftKey: true }); }); };
  const reply = async () => { await act(async () => waiting.shift()!([{ id: row.action, action: row.action, label: row.label }])); };
  return { view, target, requestContextMenu, onAction, replace, nodes, open, reply };
}

it.each(row.retireOn)("retires the tree request on %s", async change => {
  const { open, target, reply, replace, nodes, requestContextMenu } = mount();
  target.focus();
  await open();
  if (change === "refocus") { target.blur(); target.focus(); }
  expect(requestContextMenu).toHaveBeenCalledWith(expect.objectContaining({ windowInstanceId: row.window }));
  if (change === "replace") replace(row.replacement);
  if (change === "remove") nodes.clear();
  if (change === "escape") fireEvent.keyDown(target, { key: "Escape" });
  await reply();
  expect(document.body.textContent).not.toContain(row.label);
});

it("dispatches only while the same tree row owns the action", async () => {
  const { open, reply, replace, view, onAction } = mount();
  await open();
  await reply();
  replace(row.replacement);
  fireEvent.click(view.getByText(row.label));
  expect(onAction).not.toHaveBeenCalled();
  await open();
  await reply();
  fireEvent.click(view.getByText(row.label));
  expect(onAction).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ controllerId: row.replacement, action: row.action }));
});

it("retires delivered nested actions and hover callbacks with the owning window", async () => {
  const select = vi.fn(), hover = vi.fn();
  const menus: SurfaceContextMenuResult[] = [];
  function Surface() {
    const start = useWindowSurfaceMenuV1(row.controller, row.surface);
    return <button onClick={event => void start(event.currentTarget, async open => {
      const result = await open(async () => [], { menu: { id: "tree", args: null }, point: { x: 1, y: 1 } }, () => [
        { id: "group", children: [{ id: row.action, onSelect: select, onHover: hover }] },
      ], undefined);
      if (result) menus.push(result);
    })}>{row.label}</button>;
  }
  const pane = (value: string) => <WindowInstanceIdContext.Provider value={value}><Surface /></WindowInstanceIdContext.Provider>;
  const view = render(pane(row.window));
  const open = async () => { await act(async () => { fireEvent.click(view.getByRole("button")); }); };
  const invoke = (index: number) => {
    const action = menus[index]!.items[0]!.children![0]!;
    action.onHover?.();
    action.onSelect?.(new Event("select"));
  };
  await open();
  await open();
  invoke(0);
  expect(select).not.toHaveBeenCalled();
  invoke(1);
  view.rerender(pane(row.replacement));
  invoke(1);
  expect(select).toHaveBeenCalledOnce();
  expect(hover).toHaveBeenCalledOnce();
});
