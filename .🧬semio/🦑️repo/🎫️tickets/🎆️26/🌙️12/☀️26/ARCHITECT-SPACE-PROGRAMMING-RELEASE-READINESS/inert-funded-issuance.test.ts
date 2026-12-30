import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./inert-funded-issuance.json";
import schema from "./inert-funded-issuance.schema.json";
test("only the ready funded source can issue its held donor", () => { expect(new Ajv().validate(schema, fixture)).toBe(true); for (const row of fixture.cases) expect(row.ready && row.sameSource && row.funded && row.space).toBe(row.issued); });
