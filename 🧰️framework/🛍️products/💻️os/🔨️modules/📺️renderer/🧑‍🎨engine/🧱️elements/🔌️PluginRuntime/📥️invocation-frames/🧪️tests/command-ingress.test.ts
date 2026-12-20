import Ajv from "ajv";
import { expect, test, vi } from "vitest";
import { parseResolvedPluginViewState } from "@semio-tech/framework";
import type { AppChannelClient } from "@semio-tech/framework/app-channel";
import { encodePackValue } from "@semio-tech/framework/packs";
import { COMMAND_INGRESS_CAPACITY_FAULT, performInvocation } from "../🟦️.ts";
import ingress from "../../../../../../🔌️plugin/🏇️mounted-owner/🧬️schema/command-ingress.json";
import law from "./command-ingress.json";

test("the mounted ingress rejects an oversized catalog command before sending it", async () => {
  const oracle = new Ajv({ strict: true }).compile(ingress);
  const channel = { command: vi.fn(async () => []) };
  const view = parseResolvedPluginViewState({ locale: "en", terminology: "native" });
  for (const row of law) {
    const invocation = { address: { actionId: "replaceSnapshotSource" }, arguments: { value: row.unit.repeat(row.count) } };
    expect(oracle(encodePackValue(invocation).byteLength)).toBe(row.admitted);
    const before = channel.command.mock.calls.length;
    const dispatch = performInvocation(channel as unknown as AppChannelClient, 0, invocation, "action", view);
    if (row.admitted) {
      await dispatch;
      expect(channel.command).toHaveBeenCalledTimes(before + 1);
    } else {
      await expect(dispatch).rejects.toMatchObject({ fault: { code: COMMAND_INGRESS_CAPACITY_FAULT, retryable: false } });
      expect(channel.command).toHaveBeenCalledTimes(before);
    }
  }
});
