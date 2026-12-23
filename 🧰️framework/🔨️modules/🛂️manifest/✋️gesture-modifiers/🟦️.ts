/** ✋️ Gesture modifiers of an app: what holding a key does while pointing. Schema: `🧬️schema/🔣️.json`; twin of `🦀️.rs`; neutral cases: `🧪️tests/🧫️fixtures/🔣️.json`. */
import type { ShortcutRowV1 } from "../⌨️shortcuts/🟦️.ts";

/** ⌨️ A key held during a pointer gesture; `mod` is Command on Apple and Control elsewhere. */
export type GestureKeyV1 = "shift" | "alt" | "mod" | "space";

/** ✋️ One declared modifier; `utilities` empty means every utility. */
export type GestureModifierV1 = {
  readonly id: string;
  readonly keys: readonly GestureKeyV1[];
  readonly gesture: { readonly en: string; readonly de: string };
  readonly effect: { readonly en: string; readonly de: string };
  readonly utilities: readonly string[];
};

/** 📇️ The overview rows of the declared modifiers: the held keys as chords, "gesture: effect" as the label. */
export function gestureModifierRowsV1(modifiers: readonly GestureModifierV1[]): ShortcutRowV1[] {
  return modifiers.map((modifier) => ({
    controlId: `gesture:${modifier.id}`,
    label: { en: `${modifier.gesture.en}: ${modifier.effect.en}`, de: `${modifier.gesture.de}: ${modifier.effect.de}` },
    keys: modifier.keys.join("+"),
    topic: "tools",
    scope: "app",
    yields: false,
    contexts: [...modifier.utilities].map((utility) => `utility:${utility}`).sort(),
  }));
}
