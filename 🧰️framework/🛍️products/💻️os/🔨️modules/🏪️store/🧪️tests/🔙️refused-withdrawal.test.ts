/** 🔙️ The refused-withdrawal corpus against an independent fold and `node:crypto`. */
import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import corpus from "./🧫️fixtures/🔙️refused-withdrawal/🔣️.json" with { type: "json" };

type Operation = { set?: number; add?: number; assign?: number };

const fold = (operations: readonly Operation[]): number => operations.reduce((n, operation) => operation.set ?? n + (operation.add ?? 0), 0);

const contentSha256 = (n: number): string => {
  const length = (value: number) => {
    const bytes = Buffer.alloc(8);
    bytes.writeBigUInt64BE(BigInt(value));
    return bytes;
  };
  const parts = [Buffer.from(corpus.digestDomain), Buffer.from(JSON.stringify({ n }))];
  return createHash("sha256").update(Buffer.concat([Buffer.from("semio.artifact.cursor.v2"), ...parts.flatMap((part) => [length(part.length), part])])).digest("hex");
};

test("folding what was not refused yields the corpus content", () => {
  for (const row of corpus.cases) {
    const survivors = (row.edits as Operation[][]).flat().filter((_, index) => !row.refusedOperations.includes(index));
    expect(fold(survivors), row.id).toBe(row.expectedN);
    expect(contentSha256(row.expectedN), row.id).toBe(row.contentSha256);
  }
});

test("undo and redo after a withdrawal step over the surviving edits", () => {
  for (const row of corpus.cases) {
    const edits = (row.edits as Operation[][]).map((edit, at) => {
      const first = (row.edits as Operation[][]).slice(0, at).flat().length;
      return edit.filter((_, index) => !row.refusedOperations.includes(first + index));
    }).filter((edit) => edit.length > 0);
    let applied = edits.length;
    for (const step of row.steps) {
      applied += step.command === "undo" ? -1 : 1;
      expect(fold(edits.slice(0, applied).flat()), row.id).toBe(step.expectedN);
      expect(contentSha256(step.expectedN), row.id).toBe(step.contentSha256);
    }
  }
});

test("without the withdrawn creation the later edit has no value to change", () => {
  const row = corpus.unreplayable;
  const survivors = (row.edits as Operation[][]).flat().filter((_, index) => !row.refusedOperations.includes(index));
  const n = survivors.reduce<number | null>((value, operation) => operation.assign ?? (value === null ? null : (operation.set ?? value + (operation.add ?? 0))), row.initialN);
  expect(survivors.length).toBe(row.keptOperations);
  expect(n).toBe(row.expectedN);
});
