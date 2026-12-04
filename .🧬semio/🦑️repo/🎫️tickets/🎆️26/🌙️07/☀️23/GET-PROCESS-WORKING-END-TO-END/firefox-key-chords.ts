/** ⌨️ Translate authored platform-neutral shortcuts into Firefox BiDi key actions. */
const named: Readonly<Record<string, string>> = {
  Control: "\uE009", Shift: "\uE008", Alt: "\uE00A", Meta: "\uE03D",
  Delete: "\uE017", Escape: "\uE00C", Backspace: "\uE003", Enter: "\uE007",
};

export function firefoxKeyChord(key: string, platform = process.platform): { type: "keyDown" | "keyUp"; value: string }[] {
  const parts = key.length > 1 && key.includes("+") ? key.split("+") : [key];
  const modifier = platform === "darwin" ? named.Meta : named.Control;
  const values = parts.map(part => part === "Mod" ? modifier : named[part] ?? part);
  return [
    ...values.map(value => ({ type: "keyDown" as const, value })),
    ...values.reverse().map(value => ({ type: "keyUp" as const, value })),
  ];
}
