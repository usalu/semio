import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🧩️order.json";

test("atomic frame reservation fixture", () => {
  const valid = new Ajv().compile({ type: "object", required: ["extent", "steps"], properties: { extent: { const: 65537 }, steps: { type: "array", items: { type: "object", required: ["scope", "ordinal", "expect"], properties: { scope: { enum: ["A", "B"] }, ordinal: { type: "integer", minimum: 0, maximum: 1 }, expect: { enum: ["accept", "busy", "invalid"] } } } } } });
  expect(valid(fixture)).toBe(true);
  let current: string | undefined;
  let next = 0;
  for (const step of fixture.steps) {
    const result = current === undefined ? (step.ordinal === 0 ? "accept" : "invalid") : current !== step.scope ? "busy" : step.ordinal === next ? "accept" : "invalid";
    expect(result).toBe(step.expect);
    if (result === "accept") { current = step.scope; next++; }
  }
});

test("verified receiver fixture", async () => {
  const fixture = await Bun.file(new URL("./🧩️receiver.json", import.meta.url)).json();
  const valid = new Ajv().compile({
    type: "object", required: ["verifiedEvents", "refusedScopeRetainsFrame", "shutdownRetainsVerifiedUntilAccepted"],
    properties: {
      verifiedEvents: { const: 1 }, refusedScopeRetainsFrame: { const: true },
      shutdownRetainsVerifiedUntilAccepted: { const: true }
    }, additionalProperties: false
  });
  expect(valid(fixture)).toBe(true);
});

test("atomic mailbox remains dormant and reserves only after checks", async () => {
  const source = await Bun.file(new URL("../🔄️sync/📬️artifact-mailbox/🧩️atomic.rs", import.meta.url)).text();
  const disabled = source.indexOf("!state.atomic.enabled");
  const check = source.indexOf("state.atomic.order.check");
  const commit = source.indexOf("state.atomic.order.commit");
  const insertion = source.indexOf("state.slots[index] =");
  expect(disabled).toBeGreaterThanOrEqual(0);
  expect(check).toBeGreaterThan(disabled);
  expect(commit).toBeGreaterThan(check);
  expect(insertion).toBeGreaterThan(commit);
  expect(source).toContain("AtomicFrameSendError { reason, frame }");
});

test("sealed-source generation fixture rejects owner replacement", async () => {
  const fixture = await Bun.file(new URL("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/verified-source.json", import.meta.url)).json();
  const valid = new Ajv().compile({
    type: "object", required: ["ownerGenerations", "moveKeepsIdentity", "replacementChangesIdentity"],
    properties: {
      ownerGenerations: { type: "array", minItems: 2, maxItems: 2, uniqueItems: true, items: { type: "integer", minimum: 1 } },
      moveKeepsIdentity: { const: true }, replacementChangesIdentity: { const: true }
    }
  });
  expect(valid(fixture)).toBe(true);
  expect(fixture.ownerGenerations[0]).not.toBe(fixture.ownerGenerations[1]);
  const source = await Bun.file(new URL("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs", import.meta.url)).text();
  expect(source).toContain("value.checked_add(1)");
  expect(source).toContain("generation: input.generation");
  const cursor = await Bun.file(new URL("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/prepared-header.rs", import.meta.url)).text();
  expect(cursor).toContain("source.sealed_identity()!=self.identity");
  expect(cursor).toContain("self.retired=true");
  expect(cursor).toContain("effect.performed(1)");
});

test("staged atomic rows use bounded paid source reborrows", async () => {
  const source = await Bun.file(new URL("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/reborrowed-payload.rs", import.meta.url)).text();
  const identity = source.indexOf("source.sealed_identity() != self.source");
  const demand = source.indexOf("receiver.next_turn_demand");
  expect(identity).toBeGreaterThanOrEqual(0);
  expect(demand).toBeGreaterThan(identity);
  expect(source).toContain("effect.performed(work)");
  expect(source).toContain("maximum_copy_bytes: body, ..child");
  expect(source).toContain("receiver.take_row");
  expect(source).toContain("retiring.step(body, effect)");
  expect(source).not.toContain("decode_verified_atomic_backbone");
});
