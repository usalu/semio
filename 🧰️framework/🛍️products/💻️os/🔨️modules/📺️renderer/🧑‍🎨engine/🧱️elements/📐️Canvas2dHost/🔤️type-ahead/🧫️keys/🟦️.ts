/** ⌨️ Which keys belong to a text that is about to be edited, while its editor has not arrived. */
export type TypedKeyV1 = Readonly<{ key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean }>;

/** 🔤️ A character, a key that writes or erases one, the start of a composition, or a paste; every shortcut and every
 * key that only moves stays what it was. */
export function typedForTextV1({ key, ctrlKey, metaKey, altKey }: TypedKeyV1): boolean {
  if (ctrlKey || metaKey) return !altKey && key.toLowerCase() === "v";
  return [...key].length === 1 || key === "Enter" || key === "Backspace" || key === "Delete" || key === "Process" || key === "Dead";
}
