/** ⌨️ Keys and button clicks behind an unsettled command are delivered after it, in the order they came, together with viewport presses. */
// @vitest-environment jsdom
import touchOwners from "./touch-owner.json";
import { attachTouchContextMenuV1 } from "../../../👆️long-press/🟦️.ts";
import documents from "./document.json";
import controlOwners from "./control-owners.json";
import heldCases from "./held-controls.json";
import { act, cleanup, render } from "@testing-library/react";
import { useEffect, useRef, useState } from "react";
import menuShortcuts from "./menu-shortcuts.json";
import menuOwners from "./menu-owners.json";
import { ChromeAwareWindowScrollSurface, ContextMenuController, uiDataLabel } from "@semio-tech/ui-react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createInputBarrierV1, type InputBarrierV1 } from "../../../🚦️input-order/🟦️.ts";
import { activatesButtonV1, useShellHeldControlsV1 } from "../../../🏛️ShellHost/🚦️held-controls/🟦️.ts";
import { useHeldViewportInputV1 } from "../../../🚦️input-order/🖱️viewport/🟦️.ts";

const deferred = () => {
  let resolve!: (value: unknown) => void;
  const promise = new Promise<unknown>((done) => (resolve = done));
  return { promise, resolve };
};

function Shell({ barrier, seen, raise }: { readonly barrier: InputBarrierV1; readonly seen: string[]; readonly raise: (message: string) => void }) {
  const root = useRef<HTMLDivElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const camera = useRef<{ clone(): any } | null>(null);
  useShellHeldControlsV1(root, "en", raise, barrier);
  useHeldViewportInputV1(host, camera, "en", barrier);
  return (
    <div ref={root} tabIndex={0} onKeyDown={(event) => seen.push(`key ${event.key}`)}>
      <button type="button" onClick={() => seen.push("button")}>Undo</button>
      <button type="button" data-slot="task-cancel" onClick={() => seen.push("cancel")}>Cancel</button>
      <input onChange={() => undefined} />
      <div ref={host} className="semio-world-3d-host" onPointerDown={() => seen.push("viewport")} />
    </div>
  );
}

describe("keys and buttons behind a command", () => {
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  const mounted = () => {
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    const raise = vi.fn();
    const view = render(<Shell barrier={barrier} seen={seen} raise={raise} />);
    const [undo, cancel] = [...view.container.querySelectorAll("button")];
    const root = view.container.firstElementChild!;
    const key = (name: string, at: Element = root) => at.dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true }));
    const press = () => view.container.querySelector(".semio-world-3d-host")!.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    return { barrier, seen, raise, view, undo: undo!, cancel: cancel!, root, key, press };
  };

  it.each(touchOwners)("routes a held touch when $move moves", ({ move, opened }) => {
    vi.useFakeTimers();
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const surface = frame.contentDocument!.createElement("div");
    const target = document.createElement("span");
    frame.contentDocument!.body.append(surface);
    surface.append(target);
    const menu = vi.fn();
    surface.addEventListener("contextmenu", menu);
    const dispose = attachTouchContextMenuV1(surface, { holdMs: 200, slopPx: 5 });
    const touch = (type: string, pointerId: number, clientX: number) => target.dispatchEvent(Object.assign(new MouseEvent(type, { bubbles: true, clientX }), { pointerType: "touch", pointerId }));
    try {
      touch("pointerdown", 7, 0);
      if (move === "surface") document.body.append(surface);
      if (move === "other" || move === "owner") touch("pointermove", move === "owner" ? 7 : 9, 20);
      vi.advanceTimersByTime(201);
      expect(menu).toHaveBeenCalledTimes(opened);
    } finally {
      dispose();
      surface.remove();
      frame.remove();
    }
  });

  it.each(documents)("holds $document controls until the owning command settles", async row => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const container = frame.contentDocument!.createElement("section");
    frame.contentDocument!.body.append(container);
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    const view = render(<Shell barrier={barrier} seen={seen} raise={vi.fn()} />, { container });
    try {
      const root = container.firstElementChild!;
      const button = root.querySelector("button")!;
      const host = root.querySelector(".semio-world-3d-host")!;
      const source = row.document === "adopted" ? document : frame.contentDocument!;
      const target = source.createElement("span");
      host.append(target);
      const command = deferred();
      barrier.track("startTool", "user", command.promise);
      root.dispatchEvent(new KeyboardEvent("keydown", { key: "Delete", bubbles: true, cancelable: true }));
      button.click();
      target.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
      expect(seen).toEqual([]);
      await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
      await act(async () => void (await new Promise(done => setTimeout(done, 10))));
      expect(seen).toEqual(row.expected);
    } finally {
      view.unmount();
      frame.remove();
    }
  });

  it.each(controlOwners)("drops a held $input after a control changes its $change", async ({ change, input }) => {
    const { barrier, root, undo, seen, key } = mounted();
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    const pane = root.appendChild(document.createElement("section"));
    if (change === "panel") pane.dataset.slot = "panel";
    if (change === "dialog") pane.setAttribute("role", "dialog");
    if (change === "enabled") undo.setAttribute("aria-disabled", "true");
    const attribute = change === "action" ? "data-menu-action" : "data-" + change;
    const named = ["action", "gesture-command", "semio-focus", "semio-action"].includes(change);
    if (named) undo.setAttribute(attribute, "a");
    if (input === "click") undo.click();
    else key(input, undo);
    if (change === "panel" || change === "dialog") pane.appendChild(undo);
    if (change === "disabled") undo.setAttribute("aria-disabled", "true");
    if (change === "enabled") undo.removeAttribute("aria-disabled");
    if (named) undo.setAttribute(attribute, "b");
    await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
    await act(async () => void (await new Promise(done => setTimeout(done, 10))));
    expect(seen).toEqual([]);
  });

  it.each(heldCases)("keeps queued input at its origin through $change", async (row) => {
    const { barrier, root, key } = mounted();
    const [left, right] = ["left", "right"].map((id) => {
      const pane = root.appendChild(document.createElement("div"));
      pane.dataset.slot = "window";
      pane.id = id;
      return pane.appendChild(document.createElement("input"));
    }) as [HTMLInputElement, HTMLInputElement];
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    key("c");
    left.focus();
    expect(!left.dispatchEvent(new KeyboardEvent("keydown", { key: "x", bubbles: true, cancelable: true, isComposing: row.composing }))).toBe(row.held);
    right.focus();
    if (row.change === "move") right.parentElement!.appendChild(left);
    if (row.change === "replace") {
      const replacement = root.appendChild(document.createElement("div"));
      replacement.dataset.slot = "window";
      replacement.id = left.parentElement!.id;
      left.parentElement!.remove();
      replacement.appendChild(left);
    }
    if (row.change === "readonly") left.readOnly = true;
    if (row.change === "remove") left.remove();
    if (row.change === "disable") left.disabled = true;
    await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect([left.value, right.value]).toEqual([row.origin, row.other]);
  });

  it("keeps one order across keys, buttons and viewport presses, and lets cancel and typing through", async () => {
    const { barrier, seen, view, undo, cancel, key, press } = mounted();
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    key("c");
    press();
    undo.click();
    key("Escape");
    cancel.click();
    key("a", view.container.querySelector("input")!);
    key("Tab");
    expect(seen).toEqual(["cancel", "key Tab"]);
    expect(view.container.querySelector("input")!.value).toBe("");
    seen.length = 0;
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual(["key c", "viewport", "button", "key Escape"]);
    expect(view.container.querySelector("input")!.value).toBe("a");
  });

  it("lets no arrow overtake a held key inside a widget that arrows move in", async () => {
    const { barrier, seen, view, root, key } = mounted();
    const canvas = root.appendChild(document.createElement("div"));
    canvas.setAttribute("role", "application");
    key("ArrowRight", canvas);
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    key("ArrowRight", canvas);
    key("Enter", canvas);
    key("ArrowLeft", canvas);
    key("ArrowDown");
    key("ArrowUp", view.container.querySelector("input")!);
    expect(seen).toEqual(["key ArrowRight", "key ArrowRight", "key ArrowDown", "key ArrowUp"]);
    seen.length = 0;
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual(["key Enter", "key ArrowLeft"]);
  });

  it("delivers into listeners that a parent puts back in the same commit", async () => {
    const barrier = createInputBarrierV1();
    const heard: string[] = [];
    function Child() {
      const host = useRef<HTMLDivElement>(null);
      useHeldViewportInputV1(host, useRef<{ clone(): any } | null>(null), "en", barrier);
      return <div ref={host} />;
    }
    function Parent() {
      const root = useRef<HTMLDivElement>(null);
      const [, render_] = useState(0);
      useShellHeldControlsV1(root, "en", () => undefined, barrier);
      useEffect(() => barrier.subscribe(() => render_((turn) => turn + 1)), []);
      useEffect(() => {
        const listen = (event: KeyboardEvent) => heard.push(event.key);
        document.addEventListener("keydown", listen);
        return () => document.removeEventListener("keydown", listen);
      });
      return (
        <div ref={root}>
          <Child />
        </div>
      );
    }
    const view = render(<Parent />);
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    view.container.firstElementChild!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(heard).toEqual(["Escape"]);
  });

  it("holds keys and buttons behind a turn that may commit, while the viewport goes on", async () => {
    const { barrier, seen, undo, key, press } = mounted();
    const turn = deferred();
    barrier.track("worldPointerUp", "gesture", turn.promise);
    press();
    undo.click();
    key("z");
    press();
    expect(seen).toEqual(["viewport"]);
    await act(async () => {
      turn.resolve({ kind: "refused" });
      await turn.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual(["viewport", "button", "key z", "viewport"]);
  });

  it("says whether a held click met a switched-off or a missing button", async () => {
    for (const [change, english, german] of [
      [(button: HTMLButtonElement) => void (button.disabled = true), "switched off", "ausgeschaltet"],
      [(button: HTMLButtonElement) => button.remove(), "no longer there", "nicht mehr da"],
    ] as const) {
      for (const [language, words] of [["en", english], ["de", german]] as const) {
        const barrier = createInputBarrierV1();
        const said: string[] = [];
        let clicks = 0;
        function Row() {
          const root = useRef<HTMLDivElement>(null);
          useShellHeldControlsV1(root, language, (text) => said.push(text), barrier);
          return <div ref={root} />;
        }
        const view = render(<Row />);
        const button = view.container.firstElementChild!.appendChild(document.createElement("button"));
        button.addEventListener("click", () => (clicks += 1));
        const command = deferred();
        barrier.track("setOption", "user", command.promise);
        button.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
        change(button);
        await act(async () => {
          command.resolve({ kind: "applied" });
          await command.promise;
        });
        await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
        expect([clicks, said.length]).toEqual([0, 1]);
        expect(said[0]).toContain(words);
        view.unmount();
      }
    }
  });

  it("classifies trusted unmodified Enter for native activation", () => {
    const event = { isTrusted: true, key: "Enter", ctrlKey: false, shiftKey: false, altKey: false, metaKey: false };
    expect(activatesButtonV1(event)).toBe(true);
    for (const change of [{ isTrusted: false }, { key: " " }, { ctrlKey: true }, { shiftKey: true }, { altKey: true }, { metaKey: true }]) expect(activatesButtonV1({ ...event, ...change })).toBe(false);
  });

  it("replays synthetic button Enter without adding native activation", async () => {
    for (const mode of ["normal", "cancel", "disabled", "aria-disabled", "removed", "modified", "modified-disabled", "handler-click"] as const) {
      const { barrier, seen, undo, key, press } = mounted();
      undo.focus();
      if (mode === "cancel") undo.addEventListener("keydown", (event) => event.preventDefault());
      if (mode === "handler-click") undo.addEventListener("keydown", () => undo.click());
      const command = deferred();
      barrier.track("startTool", "user", command.promise);
      press();
      undo.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true, ctrlKey: mode.startsWith("modified") }));
      press();
      if (mode === "disabled") undo.disabled = true;
      if (mode === "removed") undo.remove();
      if (mode === "aria-disabled" || mode === "modified-disabled") undo.setAttribute("aria-disabled", "true");
      await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
      await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
      expect(seen).toEqual(mode === "handler-click" ? ["viewport", "button", "key Enter", "viewport"] : ["removed", "disabled", "aria-disabled"].includes(mode) ? ["viewport", "viewport"] : ["viewport", "key Enter", "viewport"]);
      cleanup();
    }
  });

  it("delivers a held click with the modifiers it was made with", async () => {
    const barrier = createInputBarrierV1();
    const held: boolean[][] = [];
    function Row() {
      const root = useRef<HTMLDivElement>(null);
      useShellHeldControlsV1(root, "en", () => undefined, barrier);
      return (
        <div ref={root}>
          <button type="button" onClick={(event) => held.push([event.ctrlKey, event.metaKey, event.shiftKey, event.altKey])}>Row</button>
        </div>
      );
    }
    const view = render(<Row />);
    const command = deferred();
    barrier.track("setActiveShot", "user", command.promise);
    for (const modifiers of [{ metaKey: true }, { shiftKey: true }, {}]) view.container.querySelector("button")!.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, ...modifiers }));
    expect(held).toEqual([]);
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(held).toEqual([[false, true, false, false], [false, false, true, false], [false, false, false, false]]);
  });

  it("keeps every character typed while a command runs, also when the field only gets the focus afterwards", async () => {
    const barrier = createInputBarrierV1();
    function Line() {
      const root = useRef<HTMLDivElement>(null);
      const field = useRef<HTMLInputElement>(null);
      const [text, setText] = useState("");
      useShellHeldControlsV1(root, "en", () => undefined, barrier);
      return (
        <div ref={root}>
          <button type="button" onClick={() => field.current!.focus()}>Search</button>
          <input ref={field} value={text} onChange={(event) => setText(event.target.value)} />
        </div>
      );
    }
    const view = render(<Line />);
    const root = view.container.firstElementChild!;
    const field = view.container.querySelector("input")!;
    const command = deferred();
    barrier.track("undo", "user", command.promise);
    const key = (name: string, at: Element) => at.dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true }));
    view.container.querySelector("button")!.click();
    for (const letter of "sph") key(letter, root);
    field.focus();
    expect(key("e", field)).toBe(false);
    for (const letter of "rx") key(letter, field);
    key("Backspace", field);
    key("e", field);
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(field.value).toBe("sphere");
  });

  it("keeps holding while a command that decides what the input means runs, and delivers when only its completion went unheard", async () => {
    vi.useFakeTimers();
    const { barrier, seen, raise, undo } = mounted();
    const started = deferred();
    barrier.track("startTool", "user", started.promise);
    undo.click();
    await act(async () => void (await vi.advanceTimersByTimeAsync(10_000)));
    expect(seen).toEqual([]);
    await act(async () => {
      started.resolve({ kind: "refused", reason: "completion-unconfirmed" });
      await started.promise;
    });
    await act(async () => void (await vi.advanceTimersByTimeAsync(10)));
    expect(seen).toEqual(["button"]);
    expect(raise).not.toHaveBeenCalled();
  });

  it("drops with a notice when the command fails", async () => {
    const { barrier, seen, raise, undo } = mounted();
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    undo.click();
    await act(async () => {
      command.resolve({ kind: "refused" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual([]);
    expect(raise).toHaveBeenCalledWith(expect.stringContaining("not used"), "warning");
  });

  it("stops holding when a command runs long", async () => {
    vi.useFakeTimers();
    const { barrier, seen, undo } = mounted();
    barrier.track("exportDocument", "user", new Promise(() => undefined));
    barrier.track("interactionSelect", "user", new Promise(() => undefined));
    undo.click();
    expect(seen).toEqual([]);
    await act(async () => void (await vi.advanceTimersByTimeAsync(3_100)));
    await act(async () => void (await vi.advanceTimersByTimeAsync(10)));
    expect(seen).toEqual(["button"]);
  });
});

function Menued({ barrier, seen }: { readonly barrier: InputBarrierV1; readonly seen: string[] }) {
  const root = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(true);
  useShellHeldControlsV1(root, "en", () => seen.push("notice"), barrier);
  return (
    <div ref={root}>
      <ContextMenuController open={open} position={{ x: 0, y: 0 }} items={[{ id: "undo", label: uiDataLabel("Undo"), onSelect: () => seen.push("undo") }]} onOpenChange={setOpen} title={uiDataLabel("Edit")} />
    </div>
  );
}

describe("a menu command behind a command", () => {
  beforeEach(() => void (document.body.dataset.shellId = "menu"));
  afterEach(() => {
    cleanup();
    delete document.body.dataset.shellId;
  });

  it.each(menuShortcuts)("leaves $modifier with $key for app shortcuts during and after a command", async ({ key, modifier }) => {
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    const view = render(<Menued barrier={barrier} seen={seen} />);
    const row = view.getByRole("menuitem");
    row.focus();
    const receive = (event: KeyboardEvent) => { if (!event.defaultPrevented) seen.push("shortcut"); };
    window.addEventListener("keydown", receive);
    const press = () => row.dispatchEvent(new KeyboardEvent("keydown", { key, [modifier]: true, bubbles: true, cancelable: true }));
    try {
      const command = deferred();
      barrier.track("startTool", "user", command.promise);
      await act(async () => { press(); });
      expect(seen).toEqual([]);
      await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
      await act(async () => void (await new Promise(done => setTimeout(done, 10))));
      expect(seen).toEqual(["shortcut"]);
      await act(async () => { press(); });
      expect(seen).toEqual(["shortcut", "shortcut"]);
      expect(row.isConnected).toBe(true);
    } finally {
      window.removeEventListener("keydown", receive);
    }
  });

  it("does not queue a browser-generated shortcut click while an app command is running", async () => {
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    const view = render(<Menued barrier={barrier} seen={seen} />);
    const row = view.getByRole("menuitem");
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    await act(async () => {
      row.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 0, shiftKey: true }));
    });
    expect.soft(row.isConnected).toBe(true);
    await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
    await act(async () => void (await new Promise(done => setTimeout(done, 10))));
    expect(seen).toEqual([]);
  });

  it.each(menuOwners)("checks the captured pane after $change using $input", async ({ change, input, delivered }) => {
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    const raise = vi.fn();
    function Windows({ revision }: { revision: number }) {
      const root = useRef<HTMLDivElement>(null);
      const [open, setOpen] = useState(true);
      useShellHeldControlsV1(root, "en", raise, barrier);
      const identity = Object.fromEntries(["window", "session-instance", "document", "space", "app"].map(field =>
        ["data-surface-" + field + "-id", field === change ? String(revision) : "0"]));
      return (
        <div ref={root}>
          <ChromeAwareWindowScrollSurface key={change === "replace" ? revision : 0} data-window-focus-boundary="" {...identity}>
            <ContextMenuController open={open} position={{ x: 0, y: 0 }} title={uiDataLabel("Edit")} onOpenChange={setOpen}
              items={[{ id: "apply", label: uiDataLabel("Apply"), onSelect: () => { seen.push("apply"); } }]} />
          </ChromeAwareWindowScrollSurface>
          <button type="button">Other pane</button>
        </div>
      );
    }
    const view = render(<Windows revision={0} />);
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    const row = view.getByRole("menuitem");
    const pane = view.container.querySelector<HTMLElement>("[data-window-focus-boundary]")!;
    expect.soft(row.closest("[data-window-focus-owner]")?.getAttribute("data-window-focus-owner")).toEqual(expect.any(String));
    expect.soft(row.closest("[data-window-focus-owner]")?.getAttribute("data-window-focus-owner")).toBe(pane.dataset.windowFocusOwner);
    await act(async () => {
      if (input === "click") row.click();
      else {
        row.focus();
        row.dispatchEvent(new KeyboardEvent("keydown", { key: input, bubbles: true, cancelable: true }));
      }
    });
    expect(view.queryByRole("menuitem")).toBeNull();
    view.getByRole("button").focus();
    view.rerender(<Windows revision={1} />);
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise(done => setTimeout(done, 10))));
    expect(seen).toEqual(delivered ? ["apply"] : []);
    expect(raise.mock.calls.length).toBe(delivered ? 0 : 1);
  });

  it("closes its menu at once and still runs in its turn after the menu is gone", async () => {
    const barrier = createInputBarrierV1();
    const seen: string[] = [];
    render(<Menued barrier={barrier} seen={seen} />);
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    const row = () => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((node) => node.textContent?.includes("Undo"));
    await act(async () => row()!.click());
    expect(row()).toBeUndefined();
    expect(seen).toEqual([]);
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual(["undo"]);
  });
});
