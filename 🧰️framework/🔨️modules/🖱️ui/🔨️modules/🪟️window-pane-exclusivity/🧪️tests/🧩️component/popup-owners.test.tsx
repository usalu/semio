import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { createShellScope, registerShellActivityRoot, ShellScopeProvider } from "../../../../🧱️elements/🐚️ShellScope/🟦️.tsx";
import { Popover, PopoverContent, PopoverTrigger } from "../../../../🧱️elements/🗨️Popover/🟦️.tsx";
import { Select, SelectContent, SelectItem, SelectTrigger } from "../../../../🧱️elements/🔽️Select/🟦️.tsx";
import { createMemoryStoragePort } from "../../../🗄️storage-port/🟦️.ts";

import { keyboardStepBackV1 } from "../../../⌨️keyboard-areas/🟦️.ts";

afterEach(cleanup);

it("returns from the panel to its own canvas even if the last canvas belongs to a nested shell", () => {
  const { container } = render(<section>
    <section data-nested=""><div data-dock-window-host=""><button role="application">Nested</button></div></section>
    <div data-dock-window-host=""><button role="application">Local</button></div>
    <div data-slot="panel"><button role="tab">Tools</button></div>
  </section>);
  const outer = container.querySelector("section")!;
  const nested = container.querySelector<HTMLElement>("[data-nested]")!;
  const release = [outer, nested].map(registerShellActivityRoot);
  try {
    const [foreign, local] = Array.from(container.querySelectorAll<HTMLElement>('[role="application"]'));
    const tab = container.querySelector<HTMLElement>('[role="tab"]')!;
    for (const previous of [foreign!, null]) {
      tab.focus();
      expect(keyboardStepBackV1(outer, tab, previous)).toBe(true);
      expect(document.activeElement).toBe(local);
    }
  } finally {
    release.forEach(dispose => dispose());
  }
});

it.each(["select", "popover"])("keeps a second shell's %s open on Escape in the first", kind => {
  const editors = ["left", "right"].map(id => {
    const scope = createShellScope({ shellId: id, storage: createMemoryStoragePort(), initialLocale: "en" });
    const root = document.createElement("section");
    const layer = document.createElement("div");
    const host = document.createElement("div");
    root.append(host, layer);
    document.body.append(root);
    scope.rootRef.current = root;
    scope.portalLayerRef.current = layer;
    const release = registerShellActivityRoot(root);
    const changed = vi.fn();
    const view = render(<ShellScopeProvider scope={scope}>
      {kind === "select" ? <Select id={id} open onOpenChange={changed}>
        <SelectTrigger aria-label={id} />
        <SelectContent><SelectItem value="one">One</SelectItem></SelectContent>
      </Select> : <Popover open onOpenChange={changed}>
        <PopoverTrigger>{id}</PopoverTrigger>
        <PopoverContent><button type="button">{id}</button></PopoverContent>
      </Popover>}
    </ShellScopeProvider>, { container: host });
    return { root, layer, release, changed, view };
  });
  try {
    for (const editor of editors) {
      expect(editor.layer.querySelector("[data-select-boundary],[data-popover-boundary]")).toBeTruthy();
      editor.changed.mockClear();
    }
    const [left, right] = editors;
    fireEvent.keyDown(left!.root, { key: "Escape" });
    expect([left!.changed.mock.calls.length, right!.changed.mock.calls.length]).toEqual([1, 0]);
  } finally {
    for (const editor of editors) {
      editor.view.unmount();
      editor.release();
      editor.root.remove();
    }
  }
});
