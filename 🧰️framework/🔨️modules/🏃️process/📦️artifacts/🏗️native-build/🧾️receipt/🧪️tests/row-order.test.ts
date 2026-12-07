import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import fixture from "./🧫️fixtures/row-order.json" with { type: "json" };
import { cargoProvenanceRowsDigestV1, orderedCargoProvenanceRowsV1 } from "../🟦️.ts";

test("ordered provenance rows retain UTF-8 order, stable ties, and portable digests", () => {
  for (const sample of fixture) {
    const original = JSON.stringify(sample.rows), result = orderedCargoProvenanceRowsV1(sample.rows);
    expect(result.rows, sample.name).toEqual(sample.ordered);
    expect(result.digest, sample.name).toBe(sample.sha256);
    expect(cargoProvenanceRowsDigestV1(sample.rows), sample.name).toBe(sample.sha256);
    expect(Buffer.from(sha256(new TextEncoder().encode(JSON.stringify(result.rows)))).toString("hex"), sample.name).toBe(sample.sha256);
    expect(JSON.stringify(sample.rows), sample.name).toBe(original);
  }
});
