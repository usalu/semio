import { expect, test } from "vitest";
import Ajv from "ajv";
import { parseResolvedPluginViewState } from "@semio-tech/framework";
import { performInvocation, invocationReceiptAcceptedV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import cases from "./invocation-receipt.json";

test("only an actual invocation frame proves a synchronous command returned", async () => {
  const oracle = new Ajv().compile({ type: "object", required: ["id", "frame", "accepted"], additionalProperties: false, properties: { id: { type: "string" }, frame: { type: "boolean" }, accepted: { type: "boolean" } }, if: { properties: { frame: { const: true } } }, then: { properties: { accepted: { const: true } } }, else: { properties: { accepted: { const: false } } } });
  const frame = { Invocation: { in_reply_to: cases.sequence, output: [], diagnostics: [], ui_scope: [], history_patch: [], messages: [], mutations: [], inverse_group: [] } };
  for (const row of cases.cases) {
    expect(oracle(row)).toBe(true);
    const client = { command: async () => row.frame ? [frame] : [] };
    const response = await performInvocation(client as never, 1, { address: { actionId: "import" } }, "action", parseResolvedPluginViewState({ locale: "en", terminology: "native" }));
    expect(invocationReceiptAcceptedV1(response)).toBe(row.accepted);
  }
});
