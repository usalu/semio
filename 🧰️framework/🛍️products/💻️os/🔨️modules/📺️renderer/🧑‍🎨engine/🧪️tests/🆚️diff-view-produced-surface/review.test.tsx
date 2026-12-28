// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import type { ComponentSceneHostProps, ContextMenuItemSpec } from "@semio-tech/framework";
import { WindowInstanceIdContext } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { graphKeyIntent } from "../../🧱️elements/🕸️NodeGraph/⌨️keymap/🟦️.ts";
import { world3dSuggestionsKeyChord } from "../../🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { DiffViewHost } from "../../🧱️elements/🔺️DiffViewHost/🟦️.tsx";
import { GraphTimelineHost } from "../../🧱️elements/🌳️GraphTimelineHost/🟦️.tsx";
import { EventFeedHost } from "../../🧱️elements/📡️EventFeedHost/🟦️.tsx";

const hosts = { diffView: DiffViewHost, graphTimeline: GraphTimelineHost, eventFeed: EventFeedHost };
const fixture: {
  shortcuts: { key: string; opens: boolean; shiftKey?: boolean; ctrlKey?: boolean; altKey?: boolean; metaKey?: boolean; isComposing?: boolean; repeat?: boolean }[];
  target: { x: number; y: number; width: number; height: number };
  anchor: { x: number; y: number };
  windows: [string, string]; scenes: { kind: keyof typeof hosts; value: object; hits: object[] }[] } = JSON.parse(readFileSync(resolve(import.meta.dirname, "review.json"), "utf8"));

afterEach(cleanup);

it.each(fixture.shortcuts)("shares $key menu ownership with world and node graph views", ({ opens, ...event }) => {
  const press = new KeyboardEvent("keydown", event);
  expect(world3dSuggestionsKeyChord(press)).toBe(opens);
  expect(graphKeyIntent(press)?.kind === "menu").toBe(opens);
});

it.each(fixture.scenes)("keeps $kind menus with the most recent request in the originating window", async ({ kind, value, hits }) => {
  const waiting: ((rows: ContextMenuItemSpec[]) => void)[] = [];
  const requestContextMenu = vi.fn(() => new Promise<ContextMenuItemSpec[]>(resolve => waiting.push(resolve)));
  const onAction = vi.fn();
  const pane = (windowId: string) => createElement(WindowInstanceIdContext.Provider, { value: windowId },
    createElement(hosts[kind], { node: { type: "componentScene", componentKind: kind, surfaceId: "review", controllerId: "owner", [kind]: value }, requestContextMenu, onAction } as ComponentSceneHostProps));
  const [left, right] = fixture.windows;
  const view = render(pane(left));
  const open = () => fireEvent.contextMenu(view.container.querySelector(hits.length ? "[data-shared-border-cell]" : "[data-surface-id]")!, { clientX: 34, clientY: 23 });
  const reply = async (index: number, label: string) => {
    await act(async () => { waiting[index]!([{ id: label, label, action: label, args: { surfaceId: "foreign" } }]); });
  };
  open();
  expect(requestContextMenu).toHaveBeenCalledWith(expect.objectContaining({ windowInstanceId: left, surface: { surfaceId: "review", kind, hits, selection: [] } }));
  view.rerender(pane(right));
  await reply(0, "Expired");
  expect(document.body.textContent).not.toContain("Expired");
  open();
  fireEvent.pointerDown(document.body);
  await reply(1, "Dismissed");
  expect(document.body.textContent).not.toContain("Dismissed");
  open();
  open();
  await reply(3, "Current");
  await reply(2, "Previous");
  expect(document.body.textContent).not.toContain("Previous");
  fireEvent.click(view.getByText("Current"));
  expect(onAction).toHaveBeenCalledExactlyOnceWith({ controllerId: "owner", action: "Current", args: { surfaceId: "review" } });
});

it.each(fixture.scenes)("opens $kind from the focused keyboard target and drops late replies after focus leaves", async ({ kind, value, hits }) => {
  const waiting: ((rows: ContextMenuItemSpec[]) => void)[] = [];
  const requestContextMenu = vi.fn(() => new Promise<ContextMenuItemSpec[]>(resolve => waiting.push(resolve)));
  const onAction = vi.fn();
  const view = render(createElement(WindowInstanceIdContext.Provider, { value: fixture.windows[0] },
    createElement(hosts[kind], { node: { type: "componentScene", componentKind: kind, surfaceId: "review", controllerId: "owner", [kind]: value }, requestContextMenu, onAction } as ComponentSceneHostProps)));
  const target = view.container.querySelector<HTMLElement>(hits.length ? "[data-shared-border-cell]" : "[data-surface-id]")!;
  const peer = document.createElement("button");
  document.body.append(peer);
  try {
    expect(target.tabIndex).toBe(0);
    if (!hits.length) expect(target.getAttribute("aria-label")).toBeTruthy();
    expect(target.getAttribute("aria-haspopup")).toBe("menu");
    const { x, y, width, height } = fixture.target;
    target.getBoundingClientRect = () => new DOMRect(x, y, width, height);
    for (const { opens, ...event } of fixture.shortcuts) {
      target.focus();
      expect(fireEvent.keyDown(target, event)).toBe(!opens);
      expect(waiting).toHaveLength(Number(opens));
      if (!opens) continue;
      expect(requestContextMenu).toHaveBeenLastCalledWith(expect.objectContaining({
        point: fixture.anchor, windowInstanceId: fixture.windows[0], surface: { surfaceId: "review", kind, hits, selection: [] },
      }));
      peer.focus();
      if (event.key === "F10") target.focus();
      await act(async () => waiting.shift()!([{ id: "late", label: "Late", action: "late" }]));
      expect(document.body.textContent).not.toContain("Late");
      expect(document.activeElement).toBe(event.key === "F10" ? target : peer);
    }
    expect(onAction).not.toHaveBeenCalled();
    target.focus();
    fireEvent.keyDown(target, { key: "ContextMenu" });
    await act(async () => waiting.shift()!([{ id: "open", label: "Open", action: "Open", args: { surfaceId: "foreign" } }]));
    fireEvent.click(view.getByText("Open"));
    expect(onAction).toHaveBeenCalledExactlyOnceWith({ controllerId: "owner", action: "Open", args: { surfaceId: "review" } });
  } finally { peer.remove(); }
});
