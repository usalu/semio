/** 🎸️ Played, the bass hangs on its strap from the player's shoulder: the two strap buttons are supports (pins), not two authored forces that only balance the bass in one attitude. They are declared as supports of the played pose and of the groove, so the strap gives what the swaying bass needs. Rolled, the cabinet is pushed with both hands at its two recessed side handles (10 N each): one hand at the right handle alone would turn it about the vertical, which rolling castors cannot hold.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, reword, spans } from "./hold.ts";

const STRAP = ["strap-tail", "strap-horn"];

const fix: Fix = (asset) => {
  for (const anchor of asset.anchors as { id: string; kind: string; support?: string }[]) if (STRAP.includes(anchor.id)) Object.assign(anchor, { kind: "support", support: "pin" });
  const played = asset.poses.find((pose) => pose.id === "played")! as unknown as { contacts: string[]; loads: { id: string }[] };
  played.contacts.push(...STRAP);
  played.loads.splice(0, played.loads.length, ...played.loads.filter((load) => !STRAP.includes(load.id)));
  const anchors = asset.anchors as unknown as Record<string, unknown>[], right = anchors.findIndex((anchor) => anchor.id === "push-handle");
  anchors.splice(right + 1, 0, { ...anchors[right]!, id: "push-handle-left", z: 0.318, title: { en: "Left side handle where the cabinet is pushed", de: "Linker Seitengriff, an dem die Box geschoben wird" } });
  const carried = asset.poses.find((pose) => pose.id === "carried")! as unknown as { loads: Record<string, unknown>[] }, push = carried.loads.find((load) => load.id === "push")!;
  Object.assign(push, { title: { en: "Push on the right side handle (10 N)", de: "Schub am rechten Seitengriff (10 N)" }, fxN: 10 });
  carried.loads.push({ ...push, id: "push-left", title: { en: "Push on the left side handle (10 N)", de: "Schub am linken Seitengriff (10 N)" }, anchor: "push-handle-left" });
  reword(asset, "by its right side handle (20 N against", "by its two side handles (10 N each against");
  reword(asset, "wird am rechten Seitengriff 0,6 m auf ihren Rollen nach vorn geschoben (20 N gegen", "wird an beiden Seitengriffen 0,6 m auf ihren Rollen nach vorn geschoben (je 10 N gegen");
  reword(asset, "a 20 N push at the right side handle overcomes", "a push of 10 N at each of the two side handles overcomes");
  reword(asset, "überwindet ein Schub von 20 N am rechten Seitengriff", "überwindet ein Schub von je 10 N an den beiden Seitengriffen");
  const clip = clipOf(asset, "groove");
  spans(clip, STRAP.map((anchor) => ({ anchor, fromS: 0, toS: clip.durationS })));
};

export default fix;
