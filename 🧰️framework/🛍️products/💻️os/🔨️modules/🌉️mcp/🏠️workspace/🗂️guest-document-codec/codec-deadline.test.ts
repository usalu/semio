import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./codec-deadline-fixture.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("./🦀️.rs", import.meta.url), "utf8");
const issuer = readFileSync(new URL("../../../🔌️plugin/🖥️host/🧬️component-codec/🦀️.rs", import.meta.url), "utf8");
test("codec deadline vectors use an absolute bounded runtime clock", () => {
  const schema = { type: "object", required: ["cases"], additionalProperties: false, properties: {
    cases: { type: "array", items: { type: "object", required: ["id", "now", "wall", "deadline"], additionalProperties: false,
      properties: { id: { type: "string" }, now: { type: "integer", minimum: 0 }, wall: { type: "integer", minimum: 0 }, deadline: { type: "integer", minimum: 0 } } } }
  } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) expect(row.now + row.wall).toBe(row.deadline);
  expect(source).toContain("semio_plugin_host::issued_codec_budget(");
  expect(issuer).toContain("semio_framework_job::default_now_us().unwrap_or(0).saturating_add(wall_us)");
  expect(issuer).toContain("..GUEST_CODEC_BUDGET");
});
