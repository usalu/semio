import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { expect, test } from "vitest";
import { typedOperationFaultError, TYPED_OPERATION_UNDECODABLE_FAULT } from "../🟦️.ts";

const source = readFileSync(new URL("../../../../../../../../../🔨️modules/🧵️job/📬️outcome/👷️worker/🧬️schema/🧯️terminal-fault.json", import.meta.url), "utf8");
const schema = JSON.parse(readFileSync(new URL("../../../../../../../../../🔨️modules/⚠️diagnostic/🧬️schema/🎛️controlled/🔣️.json", import.meta.url), "utf8"));

test("the pre-admitted worker fault is canonical and preserves its typed code", () => {
  const validate = new Ajv({ strict: false }).addSchema(schema).compile({ $ref: schema.$id + "#/$defs/Fault" });
  const fault = JSON.parse(source);
  expect(validate(fault), JSON.stringify(validate.errors)).toBe(true);
  expect(Buffer.byteLength(source)).toBeLessThanOrEqual(4096);
  expect(typedOperationFaultError(source).fault).toMatchObject({ origin: "framework", code: "job-session.terminal-fault", severity: "error", message: "The worker could not complete its operation.", scope: {}, retryable: false });
  expect(typedOperationFaultError("job-session.terminal-fault").fault.code).toBe(TYPED_OPERATION_UNDECODABLE_FAULT);
});
