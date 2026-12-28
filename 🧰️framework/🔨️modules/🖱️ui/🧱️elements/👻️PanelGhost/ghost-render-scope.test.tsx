import owners from "./drag-owners.json";
import { createShellScope, registerShellActivityRoot, ShellScopeProvider } from "../🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../🔨️modules/🗄️storage-port/🟦️.ts";
import sessions from "./pointer-sessions.json";
import { fireEvent, render } from "@testing-library/react";
import { describe, expect, test, vi } from "vitest";
import * as React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { GhostProvider, GhostRegionShell, createPanelGhostStore, setPanelGhostActive, usePanelGhost } from "./🟦️.tsx";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("ghost session render scope", () => {
  test.each(owners)("dims only the initiating editor when $name", ({ source, active }) => {
    vi.useFakeTimers({ toFake: ["requestAnimationFrame", "cancelAnimationFrame"] });
    const hosts = active.map((_, index) => {
      const root = document.createElement("section");
      document.body.append(root);
      const scope = createShellScope({ shellId: String(index), storage: createMemoryStoragePort(), initialLocale: "en" });
      scope.rootRef.current = root;
      const release = registerShellActivityRoot(root);
      const view = render(<ShellScopeProvider scope={scope}><GhostProvider><GhostRegionShell><canvas /></GhostRegionShell></GhostProvider></ShellScopeProvider>, { container: root });
      return { root, view, release };
    });
    try {
      const canvas = hosts[source]!.root.querySelector("canvas")!;
      const emit = (type: string, x: number) => fireEvent(canvas, new PointerEvent(type, { bubbles: true, button: 0, pointerId: 7, buttons: 1, clientX: x }));
      emit("pointerdown", 0);
      emit("pointermove", 40);
      act(() => vi.advanceTimersToNextFrame());
      expect(hosts.map(host => !!host.root.querySelector("[data-ghost]"))).toEqual(active);
    } finally {
      hosts.forEach(({ root, view, release }) => { view.unmount(); release(); root.remove(); });
      vi.useRealTimers();
    }
  });

  test.each(sessions)("respects pointer ownership when $name", async ({ steps, expected }) => {
    let ghost: ReturnType<typeof usePanelGhost>;
    function Editor() {
      ghost = usePanelGhost();
      return <GhostRegionShell><canvas /></GhostRegionShell>;
    }
    vi.useFakeTimers({ toFake: ["requestAnimationFrame", "cancelAnimationFrame"] });
    const view = render(<GhostProvider><Editor /></GhostProvider>);
    const canvas = view.container.querySelector("canvas")!;
    const seen: boolean[] = [];
    const pointer = (type: string, pointerId: number, buttons: number) => fireEvent(canvas, new PointerEvent(type, { bubbles: true, button: 0, pointerId, buttons, clientX: type === "pointerdown" ? 0 : 20 }));
    const events: Record<string, () => void> = {
      press: () => pointer("pointerdown", 1, 1),
      move: () => pointer("pointermove", 1, 1),
      released: () => pointer("pointermove", 1, 0),
      up: () => pointer("pointerup", 1, 0),
      otherMove: () => pointer("pointermove", 2, 1),
      otherUp: () => pointer("pointerup", 2, 0),
      otherCancel: () => pointer("pointercancel", 2, 0),
      begin: () => ghost!.begin(canvas),
      end: () => ghost!.end(),
      frame: () => { vi.advanceTimersToNextFrame(); },
    };
    try {
      for (const step of steps) {
        act(() => { events[step]!(); });
        if (step === "frame") seen.push(canvas.parentElement!.hasAttribute("data-ghost"));
      }
      expect(seen).toEqual(expected);
    } finally {
      view.unmount();
      vi.useRealTimers();
    }
  });

  test("starting and ending a session re-renders the dimming regions and no consumer of begin and end", async () => {
    const renders = { consumer: 0, shell: 0 };
    let ghost: ReturnType<typeof usePanelGhost>;
    const Consumer = React.memo(function Consumer() {
      ghost = usePanelGhost();
      renders.consumer += 1;
      return <i data-testid="consumer" />;
    });
    const Shell = () => {
      renders.shell += 1;
      return <GhostRegionShell data-testid="shell"><Consumer /></GhostRegionShell>;
    };
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    await act(async () => root.render(<GhostProvider><Shell /></GhostProvider>));
    const shell = () => host.querySelector<HTMLElement>('[data-testid="shell"]')!;
    const before = { ...renders };
    expect(shell().getAttribute("data-ghost")).toBeNull();
    for (let drag = 0; drag < 3; drag += 1) {
      await act(async () => ghost!.begin(null));
      expect(shell().getAttribute("data-ghost")).toBe("true");
      expect(ghost!.active).toBe(true);
      await act(async () => ghost!.end());
      expect(shell().getAttribute("data-ghost")).toBeNull();
    }
    expect(renders).toEqual(before);
    await act(async () => root.unmount());
    host.remove();
  });

  test("the store tells its subscribers once per change and not at all for a repeat", () => {
    const store = createPanelGhostStore();
    let told = 0;
    store.listeners.add(() => { told += 1; });
    setPanelGhostActive(store, true);
    setPanelGhostActive(store, true);
    setPanelGhostActive(store, false);
    expect(told).toBe(2);
  });
});
