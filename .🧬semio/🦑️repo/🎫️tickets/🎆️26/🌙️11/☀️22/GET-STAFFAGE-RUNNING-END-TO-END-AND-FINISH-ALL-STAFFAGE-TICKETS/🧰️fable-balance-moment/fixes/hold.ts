/** 🤲️ What the object fixes share: a hand that holds an object is a pin support (it gives any force the tilted object needs), declared as an anchor and as a contact span of the clip.
 * @see ../declare.ts */
import type { Asset, Clip } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";

/** 📌️ A contact span. */
export type Span = { anchor: string; fromS: number; toS: number };

/** 🎞️ The clip of an asset by id. */
export const clipOf = (asset: Asset, id: string): Clip => asset.clips.find((clip) => clip.id === id)!;

/** ✋️ Adds a hand as a pin support anchor. */
export function hand(asset: Asset, id: string, bone: string, at: { x: number; y: number; z?: number }, title: { en: string; de: string }): void {
  (asset.anchors as unknown[]).push({ id, bone, ...at, kind: "support", title, support: "pin" });
}

/** ⏱️ Replaces the spans of the given anchors of a clip and appends new ones; the spans of every other anchor stay. */
export function spans(clip: Clip, next: readonly Span[]): void {
  const named = new Set(next.map((span) => span.anchor)), list = clip.contacts as Span[];
  const kept = list.filter((span) => !named.has(span.anchor));
  list.splice(0, list.length, ...kept, ...next);
}

/** 🔔️ Moves the contact events of an anchor to new times, in order. */
export function moveEvents(clip: Clip, target: string, times: readonly number[]): void {
  (clip.events as { t: number; target?: string }[]).filter((event) => event.target === target).forEach((event, index) => (event.t = times[index]!));
}

/** 📝️ Replaces a text that occurs exactly once among the strings of the asset. */
export function reword(asset: Asset, old: string, next: string): void {
  let count = 0;
  const walk = (value: unknown): unknown => {
    if (typeof value === "string") {
      if (!value.includes(old)) return value;
      count++;
      return value.replace(old, next);
    }
    if (Array.isArray(value)) value.forEach((item, index) => (value[index] = walk(item)));
    else if (typeof value === "object" && value !== null) for (const key of Object.keys(value)) (value as Record<string, unknown>)[key] = walk((value as Record<string, unknown>)[key]);
    return value;
  };
  walk(asset);
  if (count !== 1) throw new Error(`${count} occurrences of: ${old}`);
}
