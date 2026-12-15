/** 🥁️ The push on the trolley handle is answered by the rolling resistance of the trolley's own four castors, not by the friction under the stands of the kit 1.25 m beside it (which, taken as one body with the trolley, turned the push into a couple about the vertical). The rolling resistance is declared as the load it is: 40 N against the push at the level of the castors, scaled by the same track as the push.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf } from "./hold.ts";

const fix: Fix = (asset) => {
  const anchors = asset.anchors as unknown as Record<string, unknown>[], grip = anchors.findIndex((anchor) => anchor.id === "trolley-grip");
  anchors.splice(grip + 1, 0, { id: "trolley-castors", bone: "trolley", x: 0, y: -0.165, kind: "load", title: { en: "Level of the four trolley castors, where the rolling resistance acts", de: "Höhe der vier Lenkrollen des Wagens, an der der Rollwiderstand angreift" } });
  const carried = asset.poses.find((pose) => pose.id === "carried")! as unknown as { loads: Record<string, unknown>[] }, push = carried.loads.find((load) => load.id === "push")!;
  carried.loads.push({ ...push, id: "rolling-resistance", title: { en: "Rolling resistance of the four castors against the push", de: "Rollwiderstand der vier Lenkrollen gegen den Schub" }, fxN: -(push.fxN as number), anchor: "trolley-castors" });
  const tracks = clipOf(asset, "carry").tracks as unknown as { target: string }[], track = tracks.find((candidate) => candidate.target === "load:push")!;
  tracks.push({ ...structuredClone(track), target: "load:rolling-resistance" });
};

export default fix;
