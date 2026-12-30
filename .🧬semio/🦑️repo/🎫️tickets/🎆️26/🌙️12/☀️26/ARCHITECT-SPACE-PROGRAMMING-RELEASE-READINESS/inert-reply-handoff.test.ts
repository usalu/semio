import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./inert-reply-handoff.json";
import schema from "./inert-reply-handoff.schema.json";
test("only the original funded source takes an unlocked ready reply", () => { expect(new Ajv().validate(schema, fixture)).toBe(true); for (const row of fixture.cases) expect(row.sameSource && !row.busy && row.ready && row.funded).toBe(row.moved); });
