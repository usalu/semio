import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
const paths = ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs"];

const cases = [
  { slots: 0, grant: true, cancelled: false, accepted: true, built: 0, sourceKept: false, state: "invalid" },
  { slots: 2, grant: true, cancelled: false, accepted: true, built: 0, sourceKept: true, state: "invalid" },
  { slots: 1, grant: false, cancelled: false, accepted: true, built: 0, sourceKept: true, state: "pending" },
  { slots: 1, grant: true, cancelled: true, accepted: true, built: 0, sourceKept: true, state: "pending" },
  { slots: 1, grant: true, cancelled: false, accepted: false, built: 1, sourceKept: true, state: "refused" },
  { slots: 1, grant: true, cancelled: false, accepted: true, built: 1, sourceKept: false, state: "admitted" },
];

test("SQLite independently models validation, builder entry and original source custody", () => {
  const ajv = new Ajv();
  const schema = {
    type: "array", minItems: 1, items: {
      type: "object", additionalProperties: false,
      required: ["slots", "grant", "cancelled", "accepted", "built", "sourceKept", "state"],
      properties: {
        slots: { type: "integer", minimum: 0, maximum: 2 },
        grant: { type: "boolean" }, cancelled: { type: "boolean" }, accepted: { type: "boolean" },
        built: { enum: [0, 1] }, sourceKept: { type: "boolean" },
        state: { enum: ["invalid", "pending", "refused", "admitted"] },
      },
    },
  };
  expect(ajv.validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const admission = db.query(`WITH boundary AS (
      SELECT CASE
        WHEN ?1 <> 1 THEN 'invalid'
        WHEN NOT ?2 OR ?3 THEN 'pending'
        WHEN NOT ?4 THEN 'refused'
        ELSE 'admitted' END AS state
    ) SELECT state, state IN ('refused', 'admitted') AS built,
      (?1 > 0) AND state <> 'admitted' AS sourceKept FROM boundary`);
    for (const row of cases) expect(admission.get(row.slots, +row.grant, +row.cancelled, +row.accepted))
      .toEqual({state: row.state, built: row.built, sourceKept: +row.sourceKept});
  } finally { db.close(); }
});

test("the actual fallback puts both argument decoding and the factory in the funded callback", async () => {
  const [caller, admission] = paths.map(path => readFileSync(path, "utf8"));
  const body = caller.substring(caller.indexOf("if let Some(bytes) = job.action_args.as_deref()"));
  const build = body.indexOf("let build = || {");
  expect(build).toBeGreaterThan(-1);
  const dispatch = body.indexOf("match try_admit_streamed_natural_decode");
  for (const operation of ["decode_wire_value(bytes)", "E::file_action_stream(port"]) {
    expect(body.indexOf(operation)).toBeGreaterThan(build);
    expect(body.indexOf(operation)).toBeLessThan(dispatch);
  }
  const funded = admission.substring(admission.indexOf("pub fn try_admit_streamed_natural_decode"));
  const guard = funded.indexOf("context.should_yield()");
  expect(guard).toBeGreaterThan(-1);
  expect(funded.indexOf("let stream = match stream()")).toBeGreaterThan(guard);
  expect(funded.indexOf("StreamedNaturalAdmission::Refused(error)")).toBeLessThan(funded.indexOf("bytes.take()"));
});
