/** ⌨️ Keys and button clicks behind an unsettled command are delivered after it, in the order they came, together with viewport presses. */
// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { useEffect, useRef, useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createInputBarrierV1, type InputBarrierV1 } from "../../../🚦️input-order/🟦️.ts";
import { useShellHeldControlsV1 } from "../../../🏛️ShellHost/🚦️held-controls/🟦️.ts";
import { useWorld3dHeldInputV1 } from "../../🚦️held-input/🟦️.ts";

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
  useWorld3dHeldInputV1(host, camera, "en", barrier);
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
      useWorld3dHeldInputV1(host, useRef<{ clone(): any } | null>(null), "en", barrier);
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
