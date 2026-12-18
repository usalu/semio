import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "../🧬️schema/🧫️fixture.json";
import { SignedOriginalMediaOwner } from "../🟦️.ts";

describe("signed original media loan", () => {
  it("accepts only the exact current guest loan and keeps cancellation pending", () => {
    const validate = new Ajv().compile(schema);
    expect(validate(fixture)).toBe(true);
    expect(validate({ ...fixture, loan: { ...fixture.loan, instanceId: -1 } })).toBe(false);
    const child = {}; let generation = 1n; let closed = false;
    const owner = new SignedOriginalMediaOwner(fixture.loan.documentId, () => ({ child, bindingGeneration: generation, closed }));
    owner.register(fixture, 4);
    expect(() => owner.open({ ...fixture, loan: { ...fixture.loan, instanceId: 1 } })).toThrow();
    expect(owner.open(fixture).actionSequence).toBe(4);
    expect(() => owner.open(fixture)).toThrow("signed-original-media.already-open");
    expect(owner.cancel(fixture).issued.loan).toEqual(fixture.loan);
    generation = 2n;
    expect(() => owner.cancel(fixture)).toThrow("signed-original-media.stale-owner");
    closed = true; owner.retire();
    expect(() => owner.open(fixture)).toThrow();
  });
  it("binds text draft source identity to the issued loan", () => {
    const child = {}, owner = new SignedOriginalMediaOwner(fixture.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
    const source = { kind: "text-draft", publicationRevision: BigInt(`0x${fixture.loan.baseRevision.slice(0, 16)}`).toString(), destinationDigest: "ab".repeat(32) };
    const issued = { ...fixture, source };
    owner.register(issued, 4);
    expect(owner.verify(issued).issued.source).toEqual(source);
    expect(() => owner.verify(fixture)).toThrow("signed-original-media.stale-owner");
    expect(() => owner.verify({ ...issued, source: { ...source, destinationDigest: "cd".repeat(32) } })).toThrow("signed-original-media.stale-owner");
    expect(() => owner.verify({ ...issued, source: { ...source, publicationRevision: "0" } })).toThrow("signed-original-media.invalid-source");
  });
});
