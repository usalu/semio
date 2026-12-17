/** 🧪️ Checks the language-neutral custody vector against an independent equality oracle. */
import { expect, test } from "vitest";
import equal from "fast-deep-equal";
import fixture from "../🧫️fixtures/🗂️app-replies/🔣️.json";

test("the first reply matching both correlation and instance wins", () => {
  const actual = fixture.pending.map((pending) => fixture.replies.find((reply) => equal([reply.seq, reply.instance], [pending.seq, pending.instance]))?.frames);
  expect(actual).toEqual(fixture.results);
});
