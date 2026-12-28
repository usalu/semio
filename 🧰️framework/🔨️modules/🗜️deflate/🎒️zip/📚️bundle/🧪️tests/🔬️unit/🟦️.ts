/** 🧪️ Bundles against the shared cases, read back with fflate. */
import { describe, expect, test } from "bun:test";
import { unzipSync } from "fflate";
import fixture from "../🧫️fixtures/🔣️.json";
import { BundleBudget, BundleWriter, uniqueName, type BundleFile } from "../../🟦️";

const encoder = new TextEncoder();
const bundle = (files: readonly BundleFile[], maximum: number): Uint8Array => {
  const writer = new BundleWriter();
  const chunks: Uint8Array[] = [];
  const drain = (step: () => ReturnType<BundleWriter["finish"]>): void => {
    for (let done = false; !done; ) {
      const turn = step();
      expect(turn.chunks.reduce((total, chunk) => total + chunk.length, 0)).toBeLessThan(Math.max(1, maximum) + 4096);
      chunks.push(...turn.chunks);
      done = turn.done;
    }
  };
  for (const file of files) drain(() => writer.entry(file, maximum));
  drain(() => writer.finish(maximum));
  return Uint8Array.from(chunks.flatMap((chunk) => [...chunk]));
};

describe("zip bundle", () => {
  test("stored entries in order, exact size, same bytes at every step size", () => {
    for (const row of fixture.cases) {
      const files = row.files.map((file) => ({ name: file.name, bytes: encoder.encode(file.text) }));
      const budget = new BundleBudget();
      for (const file of files) expect(budget.admit(encoder.encode(file.name).length, file.bytes.length, 1e9)).toBeNull();
      const archive = bundle(files, 1);
      expect([archive.length, budget.archiveBytes()]).toEqual([row.archiveBytes, row.archiveBytes]);
      expect(bundle(files, 65536)).toEqual(archive);
      expect(bundle(files, 0)).toEqual(archive);
      const entries = unzipSync(archive);
      expect(Object.keys(entries)).toEqual(files.map((file) => file.name));
      for (const file of files) expect(entries[file.name]).toEqual(file.bytes);
    }
  });
  test("unique names and the size budget", () => {
    for (const row of fixture.names) expect(uniqueName(row.name, (candidate) => row.taken.includes(candidate))).toBe(row.unique);
    for (const row of fixture.budget) {
      const budget = new BundleBudget();
      for (const file of row.files) expect<unknown>(budget.admit(file.nameBytes, file.dataBytes, row.maximum)).toBe(file.refusal);
    }
    const full = new BundleBudget();
    const { admitted, nameBytes, dataBytes, maximum, refusal } = fixture.count;
    for (let at = 0; at < admitted; at++) expect(full.admit(nameBytes, dataBytes, maximum)).toBeNull();
    expect<unknown>(full.admit(nameBytes, dataBytes, maximum)).toBe(refusal);
  });
});
