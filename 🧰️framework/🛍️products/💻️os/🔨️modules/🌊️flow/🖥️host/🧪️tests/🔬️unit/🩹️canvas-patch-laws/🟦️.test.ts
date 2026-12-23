/** 🧮️ Oracle of the canvas patch laws: an independent event log replay reaches the facts every sequence expects. */
import { describe, expect, it } from "vitest";
import laws from "./🧫️fixtures/🔣️.json";

interface Document {
  slider: number;
  note: string;
  added: number;
}

const replay = (ops: (string | number)[][]) => {
  const past: Document[] = [];
  let future: Document[] = [];
  let now: Document = { slider: 1, note: laws.note.first, added: 0 };
  const edit = (next: Partial<Document>) => {
    past.push(now);
    future = [];
    now = { ...now, ...next };
  };
  for (const [op, argument] of ops) {
    if (op === "slider") edit({ slider: Number(argument) });
    else if (op === "type") edit({ note: String(argument) });
    else if (op === "addSlider") edit({ added: now.added + 1 });
    else if (op === "removeAdded") edit({ added: now.added - 1 });
    else if (op === "connectAdded" || op === "collapse" || op === "explode") edit({});
    else if (op === "undo" && past.length > 0) {
      future.push(now);
      now = past.pop()!;
    } else if (op === "redo" && future.length > 0) {
      past.push(now);
      now = future.pop()!;
    }
  }
  return now;
};

describe("flow canvas patch laws", () => {
  it.each(laws.sequences)("$name", ({ ops, expect: facts }) => {
    expect(replay(ops)).toStrictEqual(facts);
  });
});
