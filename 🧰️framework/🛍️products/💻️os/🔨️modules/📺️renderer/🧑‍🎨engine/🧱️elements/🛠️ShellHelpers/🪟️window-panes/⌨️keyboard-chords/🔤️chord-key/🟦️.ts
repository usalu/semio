/** 🔤️ The key a chord is matched against. Twin of `chord_key_v1`; fixture: `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json`. */

const SPELLABLE_KEY = /^[a-z0-9[\]]$/iu;

/** 🔤️ With Command (Meta) and Alt held, a composed symbol (Option on macOS) gives way to the letter, digit or bracket of the physical key. Every other key stays what the layout typed, so AltGr text is never rewritten. */
export function chordKeyV1(key: string, code: string | undefined, meta: boolean, alt: boolean): string {
  if (!(meta && alt) || SPELLABLE_KEY.test(key)) return key;
  const physical = /^(?:Key([A-Z])|Digit([0-9]))$/u.exec(code ?? "");
  if (physical) return (physical[1] ?? physical[2]!).toLowerCase();
  return code === "BracketLeft" ? "[" : code === "BracketRight" ? "]" : key;
}

/** 🚫️ A bracket reached with Alt and without Command is typed text (AltGr+8 on German keyboards, Option+5 on macOS), never a chord. */
export function altTypedBracketV1(key: string, meta: boolean, alt: boolean): boolean {
  return alt && !meta && (key === "[" || key === "]");
}
