/** 🔬️ Proof: the shell's own path from the received `dispatchAction` effect to the encoded command writes the page deadline's counters as floats. `bun test ./proof.test.ts` */
import { expect, test } from "bun:test";
import { decodePackValue, decodePackWire, encodePackValue, packUInt } from "@semio-tech/framework/packs";
import { performInvocation } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import { hostEffectInvocationV1 } from "../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts";

test("nodeHash and the deadline counters leave the shell with the float tag", async () => {
  const guest = encodePackValue({ windowId: "generation2d-preview", windowKindId: "generation2d-preview", nodeHash: packUInt(0n), drawScene: "13c2", from: packUInt(0n), output: { drawDeadline: packUInt(0n), handle: "13c2", from: packUInt(0n) } });
  const args = decodePackWire(guest) as Record<string, unknown>;
  const scope = { pluginId: "procedural", appId: "generation2d", modeId: "edit", windowKindId: "generation2d-preview", windowInstanceId: "generation2d-preview" };
  const invocation = JSON.parse(JSON.stringify(hostEffectInvocationV1(scope, null, "flowEvalResolve", args).invocation));
  let wire: Uint8Array | undefined;
  await performInvocation({ command: async (command: Uint8Array) => ((wire = command), []) } as never, 1, invocation, "action", { locale: "en", terminology: "native" });
  const sent = (decodePackValue(wire!) as { arguments: Record<string, unknown> }).arguments;
  console.log("sent", sent);
  const output = sent.output as Record<string, unknown>;
  for (const value of [sent.nodeHash, sent.from, output.drawDeadline, output.from]) expect(typeof value).toBe("number");
});
