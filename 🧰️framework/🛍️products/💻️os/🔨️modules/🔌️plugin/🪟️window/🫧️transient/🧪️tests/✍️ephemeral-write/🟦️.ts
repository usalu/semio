import Ajv from "ajv";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

type Root = { label: string; count: number };
type Write = { window: string; label?: string; labelBytes?: number; count: number };
type Case = { name: string; writes: Write[]; expect: { refusal: string | null; applied: number; generationDelta: number; root: Root } };
type Fixture = { schema: string; law: Record<string, unknown>; window: { id: string; kind: string }; initial: Root; cases: Case[] };

const ONE_ITEM_RETAINED_BYTES = 65_536;

const FIXTURE_SCHEMA = {
  type: "object",
  additionalProperties: false,
  required: ["schema", "why", "law", "window", "initial", "cases"],
  properties: {
    schema: { const: "framework.plugin.ephemeral-write-laws.v1" },
    why: { type: "string" },
    law: { type: "object", required: ["maximumWritesPerEmit", "queuesResultPage", "journals", "persists", "unitsPerEmit", "appliesAfterDurableLanes", "cancelledOperationAppliesNothing"] },
    window: { type: "object", required: ["id", "kind"] },
    initial: { type: "object", required: ["label", "count"] },
    cases: {
      type: "array",
      minItems: 1,
      items: {
        type: "object",
        additionalProperties: false,
        required: ["name", "writes", "expect"],
        properties: {
          name: { type: "string", minLength: 1 },
          writes: { type: "array", maxItems: 8, items: { type: "object", required: ["window", "count"], oneOf: [{ required: ["label"] }, { required: ["labelBytes"] }] } },
          expect: { type: "object", additionalProperties: false, required: ["refusal", "applied", "generationDelta", "root"], properties: { refusal: { type: ["string", "null"] }, applied: { type: "integer", minimum: 0 }, generationDelta: { type: "integer", minimum: 0 }, root: { type: "object", required: ["label", "count"] } } },
        },
      },
    },
  },
} as const;

/** 🪶️ Independent reference of the unit: a `Map` keyed by window address keeps the last write, an address mismatch refuses before anything applies, an oversized root refuses its one-item footprint. */
export function referenceUnit(fixture: Fixture, writes: Write[]): Case["expect"] {
  const untouched = { refusal: null as string | null, applied: 0, generationDelta: 0, root: { ...fixture.initial } };
  if (writes.some((write) => write.window !== fixture.window.id)) return { ...untouched, refusal: "window-transient.address" };
  const latest = new Map<string, Write>();
  for (const write of writes) latest.set(write.window, write);
  let result = { ...untouched };
  for (const write of latest.values()) {
    const label = write.label ?? "x".repeat(write.labelBytes ?? 0);
    if (label.length > ONE_ITEM_RETAINED_BYTES) return { ...untouched, refusal: "window-transient.admission" };
    result = { refusal: null, applied: result.applied + 1, generationDelta: result.generationDelta + 1, root: { label, count: write.count } };
  }
  return result;
}

/** 🪶️ Third-party twin of the ephemeral write laws: Ajv validates the shared fixture and an independent `Map` reducer reproduces every expected root, refusal and generation delta the Rust registry law asserts. */
export function testEphemeralWriteOracle(): void {
  const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/✍️ephemeral-write-laws.json", import.meta.url), "utf8")) as Fixture;
  const validate = new Ajv({ strict: false }).compile(FIXTURE_SCHEMA);
  assert.ok(validate(fixture), JSON.stringify(validate.errors));
  assert.equal(fixture.law.queuesResultPage, false, "an ephemeral write queues no result page");
  assert.equal(fixture.law.journals, false, "an ephemeral write is never journaled");
  assert.equal(fixture.law.persists, false, "an ephemeral write is never persisted");
  assert.equal(fixture.law.unitsPerEmit, 1, "an emit's ephemeral writes publish as one unit");
  assert.equal(fixture.law.appliesAfterDurableLanes, true);
  assert.equal(fixture.law.cancelledOperationAppliesNothing, true);
  assert.equal(new Set(fixture.cases.map((row) => row.name)).size, fixture.cases.length, "every case name is distinct");
  for (const row of fixture.cases) assert.deepEqual(referenceUnit(fixture, row.writes), row.expect, row.name);
}

if (import.meta.main) {
  testEphemeralWriteOracle();
}
