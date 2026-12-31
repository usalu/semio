import * as React from "react";
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Mode, uiDataLabel } from "@semio-tech/ui-react";
import fixture from "../🧫️fixtures/🚪️close/🔣️.json";

afterEach(() => { cleanup(); vi.restoreAllMocks(); });

describe("rendered window close admission", () => {
  for (const row of fixture.cases) it(`${row.decision} preserves the dock until the decision settles`, async () => {
    let resolve!: (accepted: boolean) => void, reject!: (error: Error) => void;
    const decision = new Promise<boolean>((accept, refuse) => { resolve = accept; reject = refuse; });
    const request = vi.fn(() => decision), activate = vi.fn();
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    const windows = [{ id: "a", title: uiDataLabel("A"), iconId: "app-window" as const, children: <div>First document</div> }, { id: "b", title: uiDataLabel("B"), iconId: "app-window" as const, children: <div>Second document</div> }];
    const view = render(<Mode windows={windows} activeWindowId="a" onActiveWindowChange={activate} onWindowClose={request} layout={{ kind: "stack", children: windows.map(({ id }) => ({ kind: "window", windowKindId: id })) }} />);
    const ids = () => [...view.container.querySelectorAll('[data-slot="mode-dock-tab"]')].map((tab) => tab.getAttribute("data-window-id")).sort();
    const close = view.container.querySelector<HTMLElement>('[data-slot="mode-dock-tab"][data-window-id="a"] [data-slot="mode-dock-tab-close"]')!;
    expect(close).not.toBeNull();
    fireEvent.click(close);
    fireEvent.click(close);
    await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
    expect(ids()).toEqual(["a", "b"]);
    await act(async () => {
      if (row.decision === "reject") reject(new Error("save unavailable"));
      else resolve(row.decision === "accept");
      await decision.catch(() => undefined);
    });
    await waitFor(() => expect(ids()).toEqual(row.remaining));
    expect(activate.mock.calls.filter(([id]) => id === "b").length > 0).toBe(!row.remaining.includes("a"));
  });

  it("keeps a remounted pane until its own request is accepted", async () => {
    const row = fixture.remount;
    const decisions = [Promise.withResolvers<boolean>(), Promise.withResolvers<boolean>()];
    let submitted = 0;
    const request = vi.fn(() => decisions[submitted++]!.promise);
    const panes = (ids: string[]) => <Mode
      windows={ids.map((id) => ({ id, title: uiDataLabel(id), iconId: "app-window", children: <div>{id}</div> }))}
      activeWindowId={row.sibling}
      onWindowClose={request}
      layout={{ kind: "stack", children: ids.map((windowKindId) => ({ kind: "window", windowKindId })) }}
    />;
    const view = render(panes([row.window, row.sibling]));
    const ids = () => [...view.container.querySelectorAll('[data-slot="mode-dock-tab"]')].map((tab) => tab.getAttribute("data-window-id")).sort();
    const close = () => fireEvent.click(view.container.querySelector(`[data-slot="mode-dock-tab"][data-window-id="${row.window}"] [data-slot="mode-dock-tab-close"]`)!);
    close();
    await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
    view.rerender(panes([row.sibling]));
    expect(ids()).toEqual([row.sibling]);
    view.rerender(panes([row.window, row.sibling]));
    close();
    await act(async () => { decisions[0]!.resolve(true); await decisions[0]!.promise; });
    expect(ids()).toEqual(row.afterOldApproval);
    expect(request).toHaveBeenCalledTimes(2);
    await act(async () => { decisions[1]!.resolve(true); await decisions[1]!.promise; });
    expect(ids()).toEqual(row.afterNewApproval);
  });
});

describe("the only window of a work surface", () => {
  it("offers no way to close it, and offers one again beside a second window", () => {
    const windows = ["a", "b"].map((id) => ({ id, title: uiDataLabel(id.toUpperCase()), iconId: "app-window" as const, children: <div>{id}</div> }));
    const closers = (count: number) => {
      const shown = windows.slice(0, count);
      const view = render(<Mode keepLastWindow windows={shown} activeWindowId="a" layout={{ kind: "stack", children: shown.map(({ id }) => ({ kind: "window", windowKindId: id })) }} />);
      const found = view.container.querySelectorAll('[data-slot="mode-dock-tab-close"]').length;
      view.unmount();
      return found;
    };
    expect([closers(1), closers(2)]).toEqual([0, 2]);
  });
});
