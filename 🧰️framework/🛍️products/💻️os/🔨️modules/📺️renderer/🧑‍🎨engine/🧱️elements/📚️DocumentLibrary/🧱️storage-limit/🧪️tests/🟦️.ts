/** 🧱️ Law: the first edit beyond the reader's bound stops the writing of that program for good. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { OPERATIONS_PER_EDIT_V1, beyondReplayV1 } from "../../../../../../🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
import { beyondStorageV1, createStorageLimitV1, storageLimitTextV1 } from "../🟦️.ts";

const archive = (operations: number) => new TextEncoder().encode(Array.from({ length: operations }, (_, ordinal) => `\u0019edit-095baeb893b7bf53#${String(ordinal).padStart(3, "0")}`).join(""));

test("an edit is beyond storage from one operation over the reader's bound", () => {
  const bound = OPERATIONS_PER_EDIT_V1;
  expect([0, 1, bound, bound + 1].map((operations) => beyondStorageV1(archive(operations)))).toEqual([false, false, false, true]);
});

test("a program beyond the bound stays there and another one is still written", () => {
  const limit = createStorageLimitV1(), program = { pluginId: "draw" };
  expect([limit.storable(program, 1, archive(OPERATIONS_PER_EDIT_V1 + 1)), limit.snapshot().reached]).toEqual([false, true]);
  expect([limit.storable(program, 1, archive(1)), limit.storable(program, 2, archive(1))]).toEqual([false, true]);
});

test("an outbox with an edit beyond the bound is not replayed, one without is", () => {
  const record = (ordinal: number) => ({ id: `edit-095baeb893b7bf53#${String(ordinal).padStart(3, "0")}` });
  expect([[], [{ id: "edit-095baeb893b7bf53" }], [record(OPERATIONS_PER_EDIT_V1 - 1)], [record(0), record(OPERATIONS_PER_EDIT_V1)]].map(beyondReplayV1)).toEqual([false, false, false, true]);
});

test("the bound is the reader's own", () => {
  const reader = readFileSync(new URL("../../../../../../../../../🔨️modules/📡️replication/⚙️codec/🎟️history-limits/🦀️.rs", import.meta.url), "utf8");
  const declared = /MAXIMUM_FIELDS:\s*u32\s*=\s*([0-9_]+)/.exec(reader)?.[1]?.replaceAll("_", "");
  expect(Number(declared)).toBe(OPERATIONS_PER_EDIT_V1);
});

const history = (...frames: readonly (readonly [kind: number, bytes: number, unpacked?: number])[]): Uint8Array => {
  const out = [0x89, 0x53, 0x50, 0x52, 0x0d, 0x0a, 0x1a, 0x0a, ...Array(24).fill(0)];
  const varint = (value: number, into: number[]) => { for (; value >= 128; value = Math.floor(value / 128)) into.push((value & 0x7f) | 0x80); into.push(value); };
  for (const [kind, bytes, unpacked] of frames) {
    const body = [kind, unpacked === undefined ? 2 : 3];
    if (unpacked !== undefined) varint(unpacked, body);
    const head: number[] = [];
    varint(body.length + bytes, head);
    const length = head.length + body.length + bytes + 8;
    for (const part of [head, body, Array(bytes).fill(7), [0, 0, 0, 0, length & 255, (length >> 8) & 255, (length >> 16) & 255, length >>> 24]]) for (const byte of part) out.push(byte);
  }
  return Uint8Array.from([1, 0, ...out]);
};

test("an edit is beyond storage once its own records exceed the bound, however many smaller ones stand beside it", () => {
  const bound = 100_000, half = bound / 2;
  const cases = [history([3, 100], [4, half], [3, 100], [4, half], [12, 64]), history([3, 100], [4, bound - 100], [12, 64]), history([3, 100], [4, bound - 99]), history([3, 100], [4, half], [4, half]), history([3, 100], [4, 900, bound + 1])];
  expect(cases.map((bytes) => beyondStorageV1(bytes, bound))).toEqual([false, false, true, true, true]);
});

test("an outbox with an edit of more bytes than the bound is not replayed", () => {
  const record = (edit: string, ordinal: number, bytes: number) => ({ id: `edit-${edit}#${ordinal}`, payload: { exact: { operation: new Uint8Array(bytes) } } });
  const bound = 100_000, half = bound / 2 + 1;
  expect([beyondReplayV1([record("095baeb893b7bf53", 0, half), record("1111111111111111", 0, half)], bound), beyondReplayV1([record("095baeb893b7bf53", 0, half), record("095baeb893b7bf53", 1, half)], bound)]).toEqual([false, true]);
});


test("stored-file recovery labels are available in both supported languages", () => {
  const contract = JSON.parse(readFileSync(new URL("../🔣️.json", import.meta.url), "utf8"));
  for (const key of ["saveStored", "saveStoredPartial", "saveStoredFailed"] as const) {
    for (const locale of ["en", "de"]) {
      expect(storageLimitTextV1(locale, key)).toBe(contract.texts[key][locale]);
      expect(contract.texts[key][locale].length).toBeGreaterThan(0);
    }
  }
});
