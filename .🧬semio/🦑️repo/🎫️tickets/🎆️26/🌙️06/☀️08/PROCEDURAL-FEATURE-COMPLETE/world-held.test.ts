import { createElement, useRef } from "react";
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import rows from "./world-held-fixture.json";
import { createInputBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts";
import { useWorld3dHeldInputV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🚦️held-input/🟦️.ts";

afterEach(cleanup);
const cameraAt = (at: number): { at: number; clone: () => any } => ({ at, clone: () => cameraAt(at) });
test("actual world held input replays ordered pointers with captured camera", async () => {
  const barrier = createInputBarrierV1();
  const camera = { current: cameraAt(1) };
  const seen: unknown[] = [];
  let release!: (value: {kind: string}) => void;
  const command = new Promise<{kind: string}>(resolve => { release = resolve; });
  function View() {
    const host = useRef<HTMLDivElement>(null);
    useWorld3dHeldInputV1(host, camera, "en", barrier);
    const note = (event: any) => seen.push([event.type, event.clientX, event.shiftKey, camera.current.at]);
    return createElement("div", { ref: host, onPointerDown: note, onPointerUp: note }, createElement("canvas"));
  }
  const view = render(createElement(View));
  const canvas = view.container.querySelector("canvas")!;
  barrier.track("startTool", "user", command);
  canvas.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, cancelable: true, clientX: 10, shiftKey: true }));
  camera.current = cameraAt(2);
  canvas.dispatchEvent(new MouseEvent("pointerup", { bubbles: true, cancelable: true, clientX: 20 }));
  expect(seen).toEqual([]);
  await act(async () => { release({kind: "applied"}); await command; });
  await act(async () => { await new Promise(done => setTimeout(done, 10)); });
  expect(seen).toEqual(rows.events);
  expect(camera.current.at).toBe(2);
});
