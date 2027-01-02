import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import schema from "../../../../../../../../../../🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/published-commit.schema.json";
import shared from "../../../../../../../../../../🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/published-commit-cases.json";
import cases from "./published-cases.json";
import { decodePublishedArgs, publishedArgsRequirePack, publishedPackArgs } from "./published.ts";
import { encodePackValue, decodePackValue, isPackInteger } from "@semio-tech/framework/packs";

for (const row of cases.cases) test("published staged values: " + row.id, () => {
  const result = decodePublishedArgs(row.wire);
  if ("negativeZero" in row) expect(Object.is(result?.value, -0)).toBe(true);
  else if ("result" in row) expect(result).toEqual(row.result);
  else expect(result).toBeUndefined();
  expect(publishedArgsRequirePack(result)).toBe("requiresPack" in row && row.requiresPack === true);
});

test("shared publication shapes agree with the independent schema validator", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  for (const row of shared.shape) {
    expect(validate(row.wire), row.id).toBe(row.valid);
    if (!row.valid) expect(decodePublishedArgs(row.wire), row.id).toBeUndefined();
    else expect(decodePublishedArgs(row.wire), row.id).toBeDefined();
  }
});

test("shared numeric vectors retain available exact JS values and flag Pack-only types", () => {
  const supported = new Set(["min-int", "max-int", "max-uint", "ifc-instance", "smallest-subnormal", "negative-zero", "integer-float"]);
  const packOnly = new Set(["min-int", "max-int", "max-uint", "negative-zero", "integer-float"]);
  for (const [id, tag, payload] of shared.numeric) {
    const args = decodePublishedArgs({ value: [tag, payload] });
    expect(args !== undefined, String(id)).toBe(supported.has(String(id)));
    expect(publishedArgsRequirePack(args)).toBe(packOnly.has(String(id)));
    if (args && tag !== "float" && packOnly.has(String(id))) {
      expect(args.value).toBe(payload);
      expect(publishedPackArgs(args)?.value).toEqual({ kind: tag, value: BigInt(payload) });
    }
  }
});

test("the direct actor Pack encoder receives original integer carriers", () => {
  const args = decodePublishedArgs({ instanceId: ["uint", "7"], nested: ["list", [["int", "-3"], ["float", "3ff8000000000000"]]] })!;
  const packed = publishedPackArgs(args)!;
  const decoded = decodePackValue(encodePackValue({ ...packed, windowId: "window" })) as any;
  expect(isPackInteger(decoded.instanceId)).toBe(true);
  expect(decoded.instanceId.kind).toBe("uint");
  expect(decoded.instanceId.value).toBe(7n);
  expect(isPackInteger(decoded.nested[0])).toBe(true);
  expect(decoded.nested[0].kind).toBe("int");
  expect(decoded.nested[0].value).toBe(-3n);
  expect(decoded.nested[1]).toBe(1.5);
  expect(Object.isFrozen(args)).toBe(true);
});
