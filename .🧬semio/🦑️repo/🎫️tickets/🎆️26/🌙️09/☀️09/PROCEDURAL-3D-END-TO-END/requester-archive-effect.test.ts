import { expect, test } from "bun:test";
import { requesterArchiveEffect } from "./requester-archive-effect.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧪️tests/🧫️fixtures/📬️effect-origin/🔣️.json" with { type: "json" };

test("retains the native operation origin and document bytes", () => {
  const row = fixture.effects[0]!;
  const actual = requesterArchiveEffect(row)!;
  expect(actual.loadDocument.pack).toEqual(row.val.docPack);
  expect(actual.loadDocument.spr).toEqual(row.val.spr);
  expect(actual.operationOrigin.operation).toBe(9007199254740993n);
  expect(actual.operationOrigin.generation).toBe(9n);
  expect(requesterArchiveEffect({tag:"notify"})).toBeUndefined();
  expect(() => requesterArchiveEffect({ ...row, val: { ...row.val, origin: { ...row.val.origin, attempt: 0 } } })).toThrow();
});
