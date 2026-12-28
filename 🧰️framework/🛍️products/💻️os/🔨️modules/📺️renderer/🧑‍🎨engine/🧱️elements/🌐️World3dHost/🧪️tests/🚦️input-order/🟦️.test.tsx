/** 🚦️ Pointer input that follows an unsettled command is delivered after it, in order and unchanged; a failed command drops it with a notice. */
// @vitest-environment jsdom
import owners from "../../../⌨️editor-input/🧪️tests/🧫️fixtures/viewport-owner.json";
import { act, cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createHeldInputV1, createInputBarrierV1, createSendLaneV1, type InputBarrierV1 } from "../../../🚦️input-order/🟦️.ts";
import { useHeldViewportInputV1 } from "../../../🚦️input-order/🖱️viewport/🟦️.ts";
import { TransientNoticePortContext } from "../../../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts";

const deferred = () => {
  let resolve!: (value: unknown) => void;
  const promise = new Promise<unknown>((done) => (resolve = done));
  return { promise, resolve };
};

describe("input barrier", () => {
  it("waits for a person's commands only and says when one failed", async () => {
    const barrier = createInputBarrierV1();
    const heard: boolean[] = [];
    barrier.subscribe((failed) => heard.push(failed));
    for (const action of ["worldPointerMove", "setCamera", "interactionHover"]) barrier.track(action, "user", new Promise(() => undefined));
    barrier.track("startTool", "guest", new Promise(() => undefined));
    expect(barrier.pending()).toBe(false);
    const [first, second] = [deferred(), deferred()];
    barrier.track("startTool", undefined, first.promise);
    barrier.track("undo", "user", second.promise);
    first.resolve({ kind: "refused" });
    await first.promise;
    expect([barrier.pending(), heard]).toEqual([true, []]);
    second.resolve({ kind: "applied" });
    await second.promise;
    await Promise.resolve();
    expect([barrier.pending(), heard]).toEqual([false, [true]]);
  });

  it("stays pending until what the command changed is published", async () => {
    const barrier = createInputBarrierV1();
    const refresh = deferred();
    barrier.publishedBy(() => refresh.promise);
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    command.resolve({ kind: "applied" });
    await new Promise((done) => setTimeout(done));
    expect(barrier.pending()).toBe(true);
    refresh.resolve(undefined);
    await new Promise((done) => setTimeout(done));
    expect(barrier.pending()).toBe(false);
  });

  it("keeps the order, merges hover moves and lets a press replace the hover before it, is bounded and stops when delivery makes it wait again", () => {
    let waiting = true;
    const full = vi.fn();
    const held = createHeldInputV1<string>(() => waiting, (entry) => entry.startsWith("down"), full, 3);
    expect([held.offer("move1", true), held.offer("move2", true), held.offer("down1", false), held.offer("up1", false), held.offer("down2", false), held.offer("up2", false)]).toEqual([true, true, true, true, true, true]);
    expect(full).toHaveBeenCalledTimes(1);
    const delivered: string[] = [];
    waiting = false;
    held.flush((entry) => {
      delivered.push(entry);
      if (entry === "down1") waiting = true;
    });
    expect([delivered, held.size()]).toEqual([["down1"], 2]);
    expect(held.offer("down3", false)).toBe(true);
    waiting = false;
    held.flush((entry) => delivered.push(entry));
    expect(delivered).toEqual(["down1", "up1", "down2", "down3"]);
    expect(held.offer("down4", false)).toBe(false);
  });
});

describe("send lane", () => {
  it("sends at once when idle and otherwise only after the turn before has settled, failed or not", async () => {
    const send = createSendLaneV1();
    const sent: string[] = [];
    const turns = [deferred(), deferred()];
    void send(() => (sent.push("down"), turns[0]!.promise));
    void send(() => (sent.push("up"), turns[1]!.promise));
    void send(() => sent.push("next down"));
    expect(sent).toEqual(["down"]);
    turns[0]!.resolve({ kind: "refused" });
    await new Promise((done) => setTimeout(done));
    expect(sent).toEqual(["down", "up"]);
    turns[1]!.resolve(undefined);
    await new Promise((done) => setTimeout(done));
    expect(sent).toEqual(["down", "up", "next down"]);
    void send(() => sent.push("idle"));
    expect(sent.at(-1)).toBe("idle");
  });
});

type Seen = [string, number, number, boolean, number];

function Viewport({ barrier, seen, camera }: { readonly barrier: InputBarrierV1; readonly seen: Seen[]; readonly camera: { current: { at: number; clone: () => any } | null } }) {
  const host = useRef<HTMLDivElement>(null);
  useHeldViewportInputV1(host, camera, "de", barrier);
  const note = (event: { type: string; clientX: number; clientY: number; shiftKey: boolean }) => seen.push([event.type, event.clientX, event.clientY, event.shiftKey, camera.current!.at]);
  return (
    <div ref={host} onPointerDown={note} onPointerUp={note} onPointerMove={note} onClick={note}>
      <canvas />
    </div>
  );
}

const cameraAt = (at: number): { at: number; clone: () => any } => ({ at, clone: () => cameraAt(at) });
const pointer = (type: string, x: number, init: PointerEventInit = {}) => new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: 7, ...init });

describe("world viewport behind a command", () => {
  afterEach(cleanup);

  it("delivers the held presses after the command, each with its own point, modifiers and camera", async () => {
    const barrier = createInputBarrierV1();
    const seen: Seen[] = [];
    const camera = { current: cameraAt(1) };
    const view = render(<Viewport barrier={barrier} seen={seen} camera={camera} />);
    const canvas = view.container.querySelector("canvas")!;
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    canvas.dispatchEvent(pointer("pointerdown", 10, { shiftKey: true }));
    canvas.dispatchEvent(pointer("pointerup", 10));
    canvas.dispatchEvent(pointer("click", 10));
    camera.current = cameraAt(2);
    canvas.dispatchEvent(pointer("pointerdown", 20));
    canvas.dispatchEvent(pointer("pointerup", 20));
    expect(seen).toEqual([]);
    await act(async () => {
      command.resolve({ kind: "applied" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual([["pointerdown", 10, 7, true, 1], ["pointerup", 10, 7, false, 1], ["click", 10, 7, false, 1], ["pointerdown", 20, 7, false, 2], ["pointerup", 20, 7, false, 2]]);
    expect(camera.current.at).toBe(2);
    canvas.dispatchEvent(pointer("pointerdown", 30));
    expect(seen.at(-1)).toEqual(["pointerdown", 30, 7, false, 2]);
  });

  it.each(owners.destinations)("checks $change before delivering a held viewport press", async ({ change, deliver }) => {
    const barrier = createInputBarrierV1();
    const seen: Seen[] = [];
    const camera = { current: cameraAt(1) };
    const raise = vi.fn();
    const view = render(<TransientNoticePortContext.Provider value={raise}><div data-slot="window" data-surface-window-id="original">
      <Viewport barrier={barrier} seen={seen} camera={camera} />
    </div></TransientNoticePortContext.Provider>);
    const canvas = view.container.querySelector("canvas")!;
    const host = canvas.parentElement!;
    const owner = change.startsWith("surface-") && change !== "surface-id" ? host.parentElement! : host;
    owner.setAttribute("data-" + change, "original");
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    canvas.dispatchEvent(pointer("pointerdown", 10));
    expect(seen).toEqual([]);
    if (change === "canvas") canvas.replaceWith(document.createElement("canvas"));
    else owner.setAttribute("data-" + change, "other");
    camera.current = cameraAt(2);
    await act(async () => { command.resolve({ kind: "applied" }); await command.promise; });
    await act(async () => void (await new Promise(done => setTimeout(done, 5))));
    expect(seen).toEqual(deliver ? [["pointerdown", 10, 7, false, 1]] : []);
    expect(camera.current.at).toBe(2);
    expect(raise).toHaveBeenCalledTimes(deliver ? 0 : 1);
  });

  it.each(owners.controls)("leaves nested %s interaction to the control", (role) => {
    const barrier = createInputBarrierV1();
    const view = render(<Viewport barrier={barrier} seen={[]} camera={{ current: cameraAt(1) }} />);
    const control = view.container.querySelector("canvas")!.parentElement!.appendChild(document.createElement("div"));
    control.setAttribute("role", role);
    const child = control.appendChild(document.createElement("span"));
    barrier.track("startTool", "user", deferred().promise);
    expect(child.dispatchEvent(pointer("pointerdown", 10))).toBe(true);
  });

  it("avoids copying the camera for live hover", () => {
    const camera = { current: { at: 1, clone: vi.fn(() => cameraAt(1)) } };
    const view = render(<Viewport barrier={createInputBarrierV1()} seen={[]} camera={camera} />);
    view.container.querySelector("canvas")!.dispatchEvent(pointer("pointermove", 1));
    expect(camera.current.clone).not.toHaveBeenCalled();
  });

  it("drops them and says so when the command is refused", async () => {
    const barrier = createInputBarrierV1();
    const seen: Seen[] = [];
    const raise = vi.fn();
    const view = render(
      <TransientNoticePortContext.Provider value={raise}>
        <Viewport barrier={barrier} seen={seen} camera={{ current: cameraAt(1) }} />
      </TransientNoticePortContext.Provider>,
    );
    const command = deferred();
    barrier.track("startTool", "user", command.promise);
    view.container.querySelector("canvas")!.dispatchEvent(pointer("pointerdown", 10));
    await act(async () => {
      command.resolve({ kind: "refused" });
      await command.promise;
    });
    await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
    expect(seen).toEqual([]);
    expect(raise).toHaveBeenCalledWith(expect.stringContaining("fehlgeschlagen"), "warning");
  });
});
