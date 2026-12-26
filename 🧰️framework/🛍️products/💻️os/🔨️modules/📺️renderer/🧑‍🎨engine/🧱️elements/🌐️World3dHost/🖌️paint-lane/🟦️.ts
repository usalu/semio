/** 🖌️ Orders one 3D paint gesture and holds later controls until its release has settled. */
import { shellInputBarrierV1, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";
import { WORLD_PAINT_IDLE, worldPaintStep, type WorldPaintEvent } from "../🧮️gumball-math/🟦️.ts";

/** 🚦️ Streams paint in order and registers the release as one edit turn. */
export function createWorldPaintLaneV1(send: (args: Record<string, unknown>) => PromiseLike<unknown>, barrier: InputBarrierV1 = shellInputBarrierV1) {
  let gesture = WORLD_PAINT_IDLE;
  let releases: (() => void)[] = [];
  const step = (event: WorldPaintEvent): void => {
    if (event.kind === "release" && gesture.objectId !== null) {
      const completion = new Promise<void>(resolve => releases.push(resolve));
      barrier.track("gestureCommit", "gesture", completion);
    }
    const next = worldPaintStep(gesture, event);
    gesture = next.gesture;
    if (next.dispatch) {
      const dispatch = next.dispatch;
      const settled = () => {
        if (dispatch.phase === "commit") releases.shift()?.();
        step({ kind: "settled" });
      };
      Promise.resolve().then(() => send(dispatch)).then(settled, settled);
    }
  };
  return step;
}
