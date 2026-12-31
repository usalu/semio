import { expect, test } from "bun:test";
import { createDocumentOpeningV1 } from "../🟦️.ts";
import fixture from "./🔣️opening-handoff.json" with { type: "json" };

test("a confirmed recovery handoff releases only the matching failed opening", () => {
  const opening = createDocumentOpeningV1();
  let notifications = 0;
  const unsubscribe = opening.subscribe(() => notifications++);
  opening.failed(fixture.documentId, Uint8Array.from(fixture.original));
  for (const { action, documentId, held, notifications: expected } of fixture.transitions) {
    if (action === "released") opening.released(documentId);
    else opening.opened(documentId);
    expect(opening.held(fixture.documentId)).toBe(held);
    expect(notifications).toBe(expected);
    if (held) expect(opening.get()).toEqual({ kind: "failed", documentId: fixture.documentId, original: Uint8Array.from(fixture.original) });
  }
  expect(opening.get()).toBeNull();
  unsubscribe();
});


test("late counters cannot recreate or replace an opening", () => {
  const opening = createDocumentOpeningV1();
  opening.loading("one");
  opening.counted("one", 9, 9);
  expect(opening.get()).toMatchObject({ kind: "loading", phase: "reading", completed: 9, total: 9 });
  opening.counted("one", 10, 12);
  expect(opening.get()).toMatchObject({ completed: 10, total: 12 });
  opening.counted("other", 1, 1);
  expect(opening.get()).toMatchObject({ documentId: "one", completed: 10 });
  opening.opened("one");
  opening.counted("one", 11, 12);
  opening.drawing("one");
  expect(opening.get()).toBeNull();
});
