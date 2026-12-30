// @vitest-environment jsdom
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { virtualFileSystemInteractionFixture } from "@semio-tech/ui/testing/fixtures";
import type { ComponentSceneHostProps, ContextMenuItemSpec } from "@semio-tech/framework";
import { WindowInstanceIdContext } from "../../🌉️scene-host-contract/🟦️.ts";
import { VirtualFileSystemHost } from "../../🗄️virtual-file-system/🟦️.tsx";
import { TableHost } from "../../../📊️Table/🟦️.tsx";
import activation from "../../🧪️tests/♿️surface-focus/activation.json" with { type: "json" };
import law from "./panes.json" with { type: "json" };

afterEach(cleanup);

const table = { columnsJson: JSON.stringify([{ id: "name", name: "Name" }]), rowsJson: JSON.stringify([{ id: "part", name: "Part" }]) };
const virtualFileSystem = {
  schemaJson: JSON.stringify({
    fileNodeKinds: Object.fromEntries(["root", "branch", "leaf"].map(id => [id, { id, name: id, descriptors: [] }])),
    descriptorKinds: {}, descriptorColumnIds: [],
  }),
  rowsJson: JSON.stringify(virtualFileSystemInteractionFixture.rows),
};

for (const { kind, componentKind, row } of law.scenes) {
  it(`${kind} discards a pointer request when focus leaves and returns`, async () => {
    const waiting = Promise.withResolvers<ContextMenuItemSpec[]>();
    const request = vi.fn(() => waiting.promise);
    const view = render(createElement(kind === "table" ? TableHost : VirtualFileSystemHost, {
      node: { type: "componentScene", componentKind, surfaceId: "list", controllerId: "app", [kind]: kind === "table" ? table : virtualFileSystem },
      onAction: vi.fn(), requestContextMenu: request,
    } as ComponentSceneHostProps));
    const target = view.container.querySelector<HTMLElement>(`tr[data-row-id="${row}"]`)!;
    const peer = view.container.appendChild(document.createElement("button"));
    target.tabIndex = 0;
    target.focus();
    fireEvent.contextMenu(target, { button: 2 });
    expect(request).toHaveBeenCalledOnce();
    peer.focus();
    target.focus();
    await act(async () => waiting.resolve([{ id: "late", label: "Late", action: "late" }]));
    expect(document.body.textContent).not.toContain("Late");
  });

  it.each(law.retire)(`${kind} retires visible and pending row menus on %s`, async change => {
    const waiting: ((value: ContextMenuItemSpec[]) => void)[] = [];
    const request = vi.fn(() => new Promise<ContextMenuItemSpec[]>(resolve => waiting.push(resolve)));
    const action = vi.fn();
    const scene = (next = "") => createElement(WindowInstanceIdContext.Provider, { value: law.windows[Number(next === "window")] },
      createElement(kind === "table" ? TableHost : VirtualFileSystemHost, {
        node: { type: "componentScene", componentKind, surfaceId: next === "surface" ? "other" : "list", controllerId: next === "controller" ? "other" : "app", [kind]: kind === "table" ? table : virtualFileSystem },
        onAction: action, requestContextMenu: next === "disabled" ? undefined : request,
      } as ComponentSceneHostProps));
    const view = render(scene());
    const open = () => fireEvent.contextMenu(view.container.querySelector(`tr[data-row-id="${row}"]`)!, { button: 2 });
    const deliver = async (label: string) => act(async () => waiting.shift()!([{ id: label, label, action: label }]));
    open();
    expect(request).toHaveBeenCalledWith(expect.objectContaining({ windowInstanceId: law.windows[0], surface: expect.objectContaining({ hits: [{ domain: "row", id: row }] }) }));
    await deliver("First action");
    expect(view.getByText("First action")).toBeTruthy();
    if (change === "replacement") open();
    else view.rerender(scene(change));
    expect(document.body.textContent).not.toContain("First action");
    if (change !== "replacement") {
      view.rerender(scene());
      open();
      view.rerender(scene(change));
    } else open();
    await deliver("Stale action");
    expect(document.body.textContent).not.toContain("Stale action");
    if (change === "replacement") {
      await deliver("Fresh action");
      fireEvent.click(view.getByText("Fresh action"));
      expect(action).toHaveBeenCalledWith(expect.objectContaining({ controllerId: "app", action: "Fresh action" }));
    }
  });
}

it.each(activation)("shares the windowed grid activation rule for %j", ({ activates, ...press }) => {
  const onAction = vi.fn();
  const view = render(createElement(TableHost, {
    node: { type: "componentScene", componentKind: "table", surfaceId: "list", controllerId: "app", table },
    onAction,
  } as ComponentSceneHostProps));
  const row = view.container.querySelector<HTMLElement>('tr[data-row-id="part"]')!;
  expect(fireEvent.keyDown(row, press)).toBe(!activates);
  expect(onAction).toHaveBeenCalledTimes(Number(activates));
});
