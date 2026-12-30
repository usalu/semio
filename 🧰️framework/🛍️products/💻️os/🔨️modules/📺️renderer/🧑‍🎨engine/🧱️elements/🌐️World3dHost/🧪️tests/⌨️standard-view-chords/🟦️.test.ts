/** ⌨️ The standard-view chords on real layouts: Option makes a digit key type a character, the chord still reads the physical key, as `event.code` says. */
import { expect, test } from "bun:test";
import { keyboardEventMatchesChord } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import fixture from "../../🧫️fixtures/⌨️standard-view-chords.json";

for (const event of fixture.events) test(event.name, () => {
  const down = { key: event.key, code: event.code, altKey: true, ctrlKey: false, metaKey: false, shiftKey: false };
  expect(fixture.chords.filter((chord) => keyboardEventMatchesChord(down, chord))).toEqual([`alt+${event.code.slice(-1)}`]);
  expect(event.chord).toBe(`alt+${event.code.slice(-1)}`);
  expect(keyboardEventMatchesChord({ ...down, altKey: false }, event.chord)).toBe(false);
});
