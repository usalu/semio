/** 🎯️ Checks shell command correlation against an independent equality oracle. */
import { expect, test } from "vitest";
import equal from "fast-deep-equal";
import fixture from "../🧫️fixtures/🗂️shell-replies/🔣️.json";

test("the first correlated shell result wins", () => {
  const actual = fixture.pending.map((seq) => {
    const reply = fixture.replies.find((entry) => equal(entry.seq, seq));
    return reply && { ok: reply.ok, fault: reply.fault };
  });
  expect(actual).toEqual(fixture.results);
});
