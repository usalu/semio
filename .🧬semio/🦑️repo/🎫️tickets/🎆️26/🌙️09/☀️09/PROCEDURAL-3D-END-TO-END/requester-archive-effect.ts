import { wireEffectToFriendly } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts";

/** 🗃️ Reads the normal host-normalized document effect without discarding its operation origin. */
export function requesterArchiveEffect(effect: any) {
  if (effect?.tag !== "load-document" && effect?.tag !== "load-operation-document") return undefined;
  const value = wireEffectToFriendly(effect, () => { throw Error("Unexpected archive Pack decoding"); });
  if (!value || typeof value !== "object" || !("loadDocument" in value)) throw Error("Invalid archive effect");
  return value;
}
