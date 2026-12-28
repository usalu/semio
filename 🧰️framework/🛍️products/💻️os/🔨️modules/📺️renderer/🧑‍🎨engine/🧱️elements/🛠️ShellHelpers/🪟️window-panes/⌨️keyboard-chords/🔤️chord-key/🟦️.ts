/** 🔤️ The key a chord is matched against. Twin of `chord_key_v1`; fixture: `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json`. */

const SPELLABLE_KEY = /^[a-z0-9[\]]$/iu;

const ASCII_KEY = /^[\x20-\x7e]$/u;

/** 🔤️ With Alt held, alone or with Command (Meta), a composed symbol (Option on macOS) gives way to the letter, digit or bracket of the physical key. With Command or Ctrl and no Alt, a bracket key that types no ASCII character (`ü`, `¨`, a dead key) gives its bracket. Every other key stays what the layout typed, so AltGr text is never rewritten. */
export function chordKeyV1(key: string, code: string | undefined, meta: boolean, ctrl: boolean, alt: boolean): string {
  const bracket = code === "BracketLeft" ? "[" : code === "BracketRight" ? "]" : undefined;
  if (bracket !== undefined && (meta || ctrl) && !alt && !ASCII_KEY.test(key)) return bracket;
  if (key === "+" && (meta || ctrl) && !alt) return "=";
  if (!(alt && (meta || !ctrl)) || SPELLABLE_KEY.test(key)) return key;
  const physical = /^(?:Key([A-Z])|Digit([0-9]))$/u.exec(code ?? "");
  if (physical) return (physical[1] ?? physical[2]!).toLowerCase();
  return bracket ?? key;
}

/** 🚫️ A bracket reached with Alt and without Command is typed text (AltGr+8 on German keyboards, Option+5 on macOS), never a chord. */
export function altTypedBracketV1(key: string, meta: boolean, alt: boolean): boolean {
  return alt && !meta && (key === "[" || key === "]");
}
