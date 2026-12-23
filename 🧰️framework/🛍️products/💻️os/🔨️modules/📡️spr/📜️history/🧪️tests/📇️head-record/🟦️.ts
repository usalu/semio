/** 📇️ The history head twin against the language-neutral rows, with a third-party BLAKE3. */
import { blake3 } from "@noble/hashes/blake3.js";
import { describe, expect, it } from "vitest";
import law from "../🧫️fixtures/📇️head-record/🔣️.json";
import { crc32c, decodeHistoryHeadState, HISTORY_HEADER_BYTES, historyHead, REC_COMMIT, REC_DOC, REC_EDIT, REC_HEAD, REC_TRANSITION, REC_VIEWER } from "../../📇️head/🟦️.ts";

type Row = { kind: number; payload: Uint8Array };

const bytes = (...parts: ArrayLike<number>[]) => Uint8Array.from(parts.flatMap((part) => Array.from(part)));
const word = (value: number) => [value & 255, (value >>> 8) & 255, (value >>> 16) & 255, (value >>> 24) & 255];

function frame(row: Row): Uint8Array {
  const body = bytes([row.kind, 0], row.payload);
  const length: number[] = [];
  let rest = body.length;
  for (; rest >= 128; rest = Math.floor(rest / 128)) length.push((rest % 128) | 128);
  length.push(rest);
  return bytes(length, body, word(crc32c(body)), word(length.length + body.length + 8));
}

const header = new Uint8Array(HISTORY_HEADER_BYTES).fill(7);
const log = (rows: Row[]) => bytes(header, ...rows.map(frame), frame({ kind: REC_COMMIT, payload: new Uint8Array(61) }));
/** 🔗️ The binding a writer makes for a head covering every record of `rows`, the document record first and then edits. */
const binding = (rows: Row[]) => blake3(blake3(bytes(blake3(header), ...rows.map((row) => blake3(frame(row))))));

describe("history head", () => {
  const state = Uint8Array.from(law.state);
  const events: Row[] = [
    { kind: REC_DOC, payload: bytes([1, 2, 3]) },
    { kind: REC_EDIT, payload: bytes([4, 5, 6]) },
  ];
  const bound = blake3(bytes(blake3(bytes(blake3(header), ...events.map((row) => blake3(frame(row)))))));
  const head: Row = { kind: REC_HEAD, payload: bytes([1], word(1), word(0), word(0), word(0), bound, blake3(state), state) };

  it("matches the CRC-32C check value", () => expect(crc32c(new TextEncoder().encode("123456789"))).toBe(0xe3069283));

  for (const row of law.rows) {
    it(row.change, () => {
      const changed = head.payload.slice();
      changed[changed.length - 1]! ^= 1;
      const rows: Record<string, Row[]> = {
        none: [...events, head],
        "append-edit": [...events, head, { kind: REC_EDIT, payload: bytes([9]) }],
        "append-transition": [...events, head, { kind: REC_TRANSITION, payload: bytes([9]) }],
        "append-viewer": [...events, head, { kind: REC_VIEWER, payload: bytes([9]) }],
        "alter-earlier-record": [{ kind: REC_DOC, payload: bytes([1, 2, 2]) }, events[1]!, head],
        "alter-state": [...events, { kind: REC_HEAD, payload: changed }],
        "truncate-head": [...events, { kind: REC_HEAD, payload: head.payload.slice(0, 40) }],
        "remove-head": events,
      };
      const found = historyHead(log(rows[row.change]!), blake3);
      expect(found.outcome).toBe(row.outcome);
      if (found.outcome === "current") expect({ ...found, state: Array.from(found.state) }).toEqual({ outcome: "current", state: law.state, edits: 1, transitions: 0, laterEdits: row.laterEdits, laterTransitions: row.laterTransitions });
    });
  }

  it("splits a current state into how far it follows the log, its revision, its position and its snapshot", () => {
    const position = new TextEncoder().encode('{"except":["a"]}');
    const revision = new Uint8Array(32).fill(5);
    expect(decodeHistoryHeadState(bytes(word(1), word(7), word(0), revision, word(position.length), word(0), position, [9, 8]))).toEqual({ foldVersion: 1, through: 7, revision, position: { except: ["a"] }, snapshot: Uint8Array.from([9, 8]) });
    expect(decodeHistoryHeadState(bytes(word(1), word(7), word(0), revision, word(99), word(0), [1]))).toBeNull();
  });
});
