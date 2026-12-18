import { expect, test } from "bun:test";
import Ajv from "ajv";
import lanes from "../../📬️typed-operation/🧪️tests/🔣️lanes.json";
import schema from "../../📬️typed-operation/🧪️tests/🔣️lanes.schema.json";
import { TYPED_OPERATION_PAGE_MAGIC, typedOperationResult, typedOperationPageAnswerV1, typedOperationAcknowledgements } from "../🟦️.ts";

function effect(lane: number) {
  const bytes = new Uint8Array(TYPED_OPERATION_PAGE_MAGIC.length + 30);
  bytes.set(TYPED_OPERATION_PAGE_MAGIC);
  const body = bytes.subarray(TYPED_OPERATION_PAGE_MAGIC.length);
  const view = new DataView(body.buffer, body.byteOffset, body.byteLength);
  view.setUint32(0, 1, true);
  body[24] = 1;
  body[25] = lane;
  return { tag: "send-message", val: { target: { tag: "shell", val: 1 }, payload: bytes } };
}

test("result lanes follow the shared native fixture and protected acknowledgements", () => {
  expect(new Ajv({ strict: false }).compile(schema)(lanes)).toBe(true);
  const [diagnostic, ephemeral, witness, cancel, selection, unknown] = lanes;
  expect(typedOperationResult(effect(diagnostic))?.lane).toBe(diagnostic);
  expect(() => typedOperationResult(effect(ephemeral))).toThrow();
  const page = typedOperationResult(effect(witness))!;
  expect(page.lane).toBe(witness);
  expect(() => typedOperationPageAnswerV1(page)).toThrow();
  expect(typedOperationAcknowledgements({ effects: [effect(cancel)] })).toEqual([]);
  expect(typedOperationAcknowledgements({ effects: [effect(cancel)] }, new Map([[1, () => true]]))).toHaveLength(1);
  const selectionPage = typedOperationResult(effect(selection))!;
  expect(selectionPage.lane).toBe(selection);
  expect(() => typedOperationPageAnswerV1(selectionPage)).toThrow();
  expect(() => typedOperationAcknowledgements({ effects: [effect(selection)] })).toThrow();
  expect(() => typedOperationResult(effect(unknown))).toThrow();
});
