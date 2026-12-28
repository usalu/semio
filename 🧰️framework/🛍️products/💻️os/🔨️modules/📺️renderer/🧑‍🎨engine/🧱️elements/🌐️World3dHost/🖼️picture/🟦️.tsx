/** 🖼️ Serves picture requests in the active world canvas. */
import { useCallback } from "../../⚛️react-port/🟦️.ts";
import { useThree } from "../🎨️mesh-render/🟦️.tsx";
import { usePictureDeliveryV1 } from "./🪝️request/🟦️.ts";
import type { WorldPictureStatus, WorldPictureView } from "./🟦️.ts";
export type { WorldPictureStatus } from "./🟦️.ts";
const scheduleCapture = (run: () => void) => {
  let frame = requestAnimationFrame(() => { frame = requestAnimationFrame(run); });
  return () => cancelAnimationFrame(frame);
};

/** 📮️ Captures each new request once and lets the host cancel or dismiss it. */
export function WorldPictureRequest({ request, onStatus }: { readonly request?: unknown; readonly onStatus: (status: WorldPictureStatus | null) => void }): null {
  const get = useThree((state) => state.get);
  const getView = useCallback(() => get() as unknown as WorldPictureView, [get]);
  usePictureDeliveryV1(request, true, getView, scheduleCapture, onStatus);
  return null;
}
