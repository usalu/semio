import { describe, expect, test } from "vitest";
import * as React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { GhostProvider, GhostRegionShell, createPanelGhostStore, setPanelGhostActive, usePanelGhost } from "./🟦️.tsx";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("ghost session render scope", () => {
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
