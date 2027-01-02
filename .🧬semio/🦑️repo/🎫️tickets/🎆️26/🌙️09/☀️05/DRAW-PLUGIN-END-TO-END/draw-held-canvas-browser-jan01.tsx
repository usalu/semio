/** ⌨️ Mounts Draw's keyboard cursor and the shell's real input queue for browser verification. */
import { createRoot } from "react-dom/client";
import { useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { useCanvasKeyboardCursorV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx";
import { useShellHeldControlsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts";
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { createShellKeyboardV1, type HeldStepV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts";
import { inputBarrierForRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts";

const writes: string[] = [];
const types: string[] = [];
const observation = { writes, types };
Object.assign(window, { observation });
const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
const pointer = {
  pointerDown: (): void => { writes.push("down"); },
  pointerMove: (): void => { writes.push("move"); },
  pointerUp: (): void => { writes.push("up"); },
  pointerInterrupted: (): void => { writes.push("interrupted"); },
  moveCamera: (): void => {},
};

function Fixture() {
  const root = useRef<HTMLDivElement>(null);
  const [armed, setArmed] = useState(false);
  const settle = useRef<() => void>(() => {});
  const barrier = inputBarrierForRootV1(root);
  useShellHeldControlsV1(root, "en", message => types.push(message), barrier);
  useLayoutEffect(() => { if (armed) settle.current(); }, [armed]);
  const cursor = useCanvasKeyboardCursorV1({
    layersJson: armed ? JSON.stringify([{ role: "meta", utility: "shapeRect", keyboardCursor: { mode: "drag", finish: null } }]) : undefined,
    camera, pointer: () => pointer, onFinish: () => {},
  });
  return <div ref={root}>
    <div id="canvas" data-drawing-surface="" tabIndex={0} role="group" style={{ width: 400, height: 300, position: "relative" }}
      onKeyDown={event => {
        types.push("down:" + event.key);
        if (event.key === "r") {
          barrier.track("setActiveUtility", "user", new Promise<void>(resolve => { settle.current = resolve; }));
          Object.assign(window, { publishTool: () => setArmed(true) });
          event.preventDefault();
          return;
        }
        cursor.onKeyDown(event);
      }}
      onKeyUp={event => { types.push("up:" + event.key); }}
    >{cursor.crosshair}</div>
    <input id="text" />
  </div>;
}


function NudgeFixture() {
  const view = useRef<HTMLCanvasElement>(null);
  const moves = useRef<unknown[]>([]);
  useLayoutEffect(() => {
    const canvas = view.current!;
    const scene = JSON.stringify([
      { role: "meta", utility: "selectDirect", pickDrag: "translateSelection", nudge: { step: 1, large: 10 } },
      { id: "shape", role: "handle", kind: "circle", x: -3, y: -3, width: 6, height: 6 },
      { role: "meta", utility: "selectDirect", gumball: { selectionIds: ["shape"] } },
    ]);
    const session = new JsonLayersCanvasSession(() => scene, { x: 0, y: 0, zoom: 4 }, () => {}, undefined,
      undefined, undefined, undefined, undefined, undefined, undefined, undefined, () => "selectDirect",
      (action, args) => { moves.current.push({ action, args }); });
    const keyDown = (event: KeyboardEvent) => { if (session.nudgeKeyDown(event.key, event.shiftKey)) event.preventDefault(); };
    const keyUp = (event: KeyboardEvent) => { session.nudgeKeyUp(event.key); };
    canvas.addEventListener("keydown", keyDown);
    canvas.addEventListener("keyup", keyUp);
    void session.attachCanvas(canvas, 160, 120, 1);
    Object.assign(window, {
      nudgeObservation: () => {
        const pixels = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
        let red = 0;
        for (let index = 0; index < pixels.length; index += 4) {
          if (pixels[index]! > 200 && pixels[index + 1]! < 50 && pixels[index + 2]! < 50 && pixels[index + 3]! > 200) red++;
        }
        return { moves: moves.current, held: session.holdsGesture(), red };
      },
    });
    return () => {
      canvas.removeEventListener("keydown", keyDown);
      canvas.removeEventListener("keyup", keyUp);
      session.detachGpu();
    };
  }, []);
  return <canvas id="nudge" ref={view} width={160} height={120} tabIndex={0} style={{ "--warning-border": "#ff0000" } as CSSProperties} />;
}


function RetainedFixture() {
  const view = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const target = view.current!;
    const keyboard = createShellKeyboardV1(inputBarrierForRootV1(target));
    const owner = { shell: target, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
    const steps: HeldStepV1[] = [];
    const submit = async (step: HeldStepV1) => { steps.push(step); };
    const keyDown = (event: KeyboardEvent) => {
      if (event.key === "ArrowRight") keyboard.held.press(event.code, "nudge", submit, owner);
    };
    const keyUp = (event: KeyboardEvent) => keyboard.held.release(event.code);
    target.addEventListener("keydown", keyDown);
    document.addEventListener("keyup", keyUp);
    Object.assign(window, { retainedObservation: () => ({ steps, held: keyboard.held.open() }) });
    return () => {
      keyboard.held.cancel();
      target.removeEventListener("keydown", keyDown);
      document.removeEventListener("keyup", keyUp);
    };
  }, []);
  return <div id="retained" ref={view} tabIndex={0} role="group" />;
}

const mode = new URL(location.href).searchParams;
createRoot(document.getElementById("app")!).render(mode.has("retained") ? <RetainedFixture /> : mode.has("nudge") ? <NudgeFixture /> : <Fixture />);

