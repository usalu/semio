import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./native-name-render-ack-cases.json";
import schema from "./native-name-render-ack.schema.json";
import { admitStagedSelection } from "./native-name-render-ack.ts";

test("only an acknowledged current surface can transfer its selected receipt", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const row of cases) expect(admitStagedSelection(row.actions), row.id).toBe(row.accept);
});
