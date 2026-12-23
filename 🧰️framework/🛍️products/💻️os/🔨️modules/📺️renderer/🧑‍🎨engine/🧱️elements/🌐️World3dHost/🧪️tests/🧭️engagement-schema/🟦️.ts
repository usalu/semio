/** 🧭️ The engagement schema admits what both World3d hosts send and refuses what neither may (ajv is the oracle). */
import Ajv from "ajv";
import { expect, it } from "vitest";
import schema from "../../🧬️schema/🧭️engagement/🔣️.json";
import fixture from "../🧫️fixtures/🧭️engagement-messages.json";

const ajv = new Ajv({ allErrors: true });
ajv.addSchema(schema);
const paths = { lane: "", pointer: "#/$defs/pointer", toolPick: "#/$defs/toolPick" } as const;

for (const [kind, path] of Object.entries(paths))
  it(`validates ${kind} messages of both hosts`, () => {
    const validate = ajv.getSchema(`${schema.$id}${path}`)!;
    for (const [verdict, rows] of [[true, fixture.valid[kind as keyof typeof paths]], [false, fixture.invalid[kind as keyof typeof paths]]] as const)
      for (const row of rows) expect(validate(row), `${JSON.stringify(row)} ${ajv.errorsText(validate.errors)}`).toBe(verdict);
  });
