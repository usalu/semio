/** 🧱️ Law: the first edit beyond the reader's bound stops the writing of that program for good. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import byteCases from "./readable-byte-scan.json";
import denseScan from "./dense-scan-work.json";
import { OPERATIONS_PER_EDIT_V1, UNREPLAYED_CHANNEL_V1, beyondReplayV1 } from "../../../../../../🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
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


test("acknowledging another document's replay notice only dismisses this page", async () => {
  const { user, unreplayedDocument } = JSON.parse(readFileSync(new URL("./unreplayed.json", import.meta.url), "utf8"));
  const first = createStorageLimitV1(), second = createStorageLimitV1();
  const notified = [first, second].map(limit => new Promise<void>(resolve => {
    const unsubscribe = limit.subscribe(() => {
      if (!limit.snapshot().lost) return;
      unsubscribe();
      resolve();
    });
  }));
  const sender = new BroadcastChannel(UNREPLAYED_CHANNEL_V1);
  try {
    sender.postMessage({ user, document: unreplayedDocument, writer: "unreplayed-writer", through: 1 });
    await Promise.all(notified);
    await first.seen();
    expect(first.snapshot().lost).toBe(false);
    expect(second.snapshot().lost).toBe(true);
  } finally {
    sender.close();
  }
});

const legacyOrdinal = (bytes:Uint8Array):boolean => {
 let text="";for(let at=0;at<bytes.length;at+=0x8000)text+=String.fromCharCode(...bytes.subarray(at,at+0x8000));
 return [...text.matchAll(/edit-[0-9a-f]{16}#(\d+)/g)].some(([,ordinal])=>Number(ordinal)>=OPERATIONS_PER_EDIT_V1);
};
const thirdPartyOrdinal = new Ajv().compile({type:"string",pattern:"edit-[0-9a-f]{16}#0*(?:[1-9][0-9]{5,}|[7-9][0-9]{4}|6[6-9][0-9]{3}|65[6-9][0-9]{2}|655[4-9][0-9]|6553[6-9])"});
const byteText = (bytes:Uint8Array):string => {let text="";for(let at=0;at<bytes.length;at+=0x8000)text+=String.fromCharCode(...bytes.subarray(at,at+0x8000));return text};
test("raw archive ordinal scan agrees with neutral cases and independent regex oracles",()=>{
 for(const row of byteCases){const backing=new Uint8Array(row.prefixLength+row.bytes.length+7);backing.fill(row.prefixByte);backing.set(row.bytes,row.prefixLength+3);const bytes=backing.subarray(3,3+row.prefixLength+row.bytes.length);expect(legacyOrdinal(bytes)).toBe(row.expected);expect(thirdPartyOrdinal(byteText(bytes))).toBe(row.expected);expect(beyondStorageV1(bytes)).toBe(row.expected)}
});
test("raw ordinal decisions agree across deterministic binary and chunk boundaries",()=>{
 let seed=0x9e3779b9;const next=()=>{seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return seed>>>0};
 const prefix=new TextEncoder().encode("edit-0123456789abcdef#");
 for(let trial=0;trial<5000;trial++){const bytes=new Uint8Array(40+next()%400);for(let i=0;i<bytes.length;i++)bytes[i]=next()&255;const at=next()%(bytes.length-prefix.length-12);bytes.set(prefix,at);const ordinal=String(next()%150000).padStart(next()%12+1,"0");bytes.set(new TextEncoder().encode(ordinal),at+prefix.length);if(trial%4===0)bytes[at+5+next()%16]=0xff;const expected=legacyOrdinal(bytes);expect(thirdPartyOrdinal(byteText(bytes))).toBe(expected);expect(beyondStorageV1(bytes)).toBe(expected)}
 for(let at=32748;at<32775;at++){const bytes=new Uint8Array(at+prefix.length+5);bytes.fill(255);bytes.set(prefix,at);bytes.set(new TextEncoder().encode("65536"),at+prefix.length);expect(beyondStorageV1(bytes)).toBe(legacyOrdinal(bytes));expect(beyondStorageV1(bytes)).toBe(true)}
});
test("every single-byte mutation of an over-limit identity preserves regex decisions",()=>{
 const original=new TextEncoder().encode("edit-0123456789abcdef#65536");
 for(let at=0;at<original.length;at++)for(let byte=0;byte<256;byte++){const bytes=original.slice();bytes[at]=byte;const expected=legacyOrdinal(bytes);expect(thirdPartyOrdinal(byteText(bytes))).toBe(expected);expect(beyondStorageV1(bytes)).toBe(expected)}
});
test("large stored archives do not materialize a full byte-for-character text copy",()=>{
 const bytes=new Uint8Array(2*1024*1024),original=String.fromCharCode;let converted=0,result=false;
 try{String.fromCharCode=(...codes:number[])=>{converted+=codes.length;return original(...codes)};result=beyondStorageV1(bytes)}finally{String.fromCharCode=original}
 expect(result).toBe(false);expect(converted).toBeLessThan(bytes.length);
});

test("dense archive prefixes preserve the ordinal limit with bounded native searches", () => {
  const descriptor = Object.getOwnPropertyDescriptor(Uint8Array.prototype, "indexOf");
  const indexOf = Uint8Array.prototype.indexOf;
  const encoder = new TextEncoder();
  for (const row of denseScan.cases) {
    const bytes = new Uint8Array(denseScan.bytes).fill(denseScan.fill);
    if (row.identity !== null) bytes.set(encoder.encode(row.identity), row.offset);
    expect(thirdPartyOrdinal(byteText(bytes))).toBe(row.expected);
    let searches = 0;
    try {
      Object.defineProperty(Uint8Array.prototype, "indexOf", {
        configurable: true, writable: true,
        value(this: Uint8Array, value: number, from?: number) {
          if (this === bytes) searches++;
          return indexOf.call(this, value, from);
        },
      });
      expect(beyondStorageV1(bytes)).toBe(row.expected);
      expect(searches).toBeLessThanOrEqual(denseScan.searchesAtMost);
    } finally {
      if (descriptor) Object.defineProperty(Uint8Array.prototype, "indexOf", descriptor);
      else Reflect.deleteProperty(Uint8Array.prototype, "indexOf");
    }
  }
});
