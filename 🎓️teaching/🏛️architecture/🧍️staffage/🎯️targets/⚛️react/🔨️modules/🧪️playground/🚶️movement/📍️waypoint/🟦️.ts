/** 📍️ Appends a route point with the same playback defaults in the inspector and floor plan. */
import type { Asset } from "@teaching/staffage";
import type { Placement } from "../../../💾️persistence/🟦️.ts";
import { locomotionClip, naturalSpeedMS } from "../../🎞️timeline/🟦️.ts";
import type { Point } from "../🟦️.ts";

export function appendWaypoint(placement: Placement, asset: Asset | undefined, point: Point): Partial<Omit<Placement, "id">> {
  const clip = asset === undefined || placement.pick?.kind === "pose" ? undefined : locomotionClip(asset, placement.pick);
  return {
    autoTiming: placement.autoTiming ?? true,
    speedMS: placement.speedMS ?? (asset === undefined ? 1.4 : naturalSpeedMS(asset, clip)),
    path: [...(placement.path ?? []), point],
    ...(placement.durationS === null ? { durationS: 5 } : {}),
    ...(clip === undefined || placement.pick !== null ? {} : { pick: { kind: "clip", clip: clip.id } }),
  };
}
