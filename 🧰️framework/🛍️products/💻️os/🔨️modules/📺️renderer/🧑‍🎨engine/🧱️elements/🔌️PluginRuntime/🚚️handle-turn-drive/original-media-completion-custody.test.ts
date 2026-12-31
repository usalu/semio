import { expect, test } from "bun:test";
import { pickOriginalMedia } from "./original-media-pick.ts";
import { createSignedOriginalMediaExchange } from "./signed-original-media-exchange.ts";
import cases from "./original-media-completion-custody.json";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 1, documentId: "doc", baseRevision: "0".repeat(64) };

for (const law of cases) test(law.name, async () => {
  const calls: string[] = [];
  const file = new File(["Mesh with original BRep"], "original.glb", { type: "model/gltf-binary" });
  const signal = new AbortController().signal;
  const exchange = createSignedOriginalMediaExchange({ loan } as never, {
    current: () => true,
    active: () => true,
    async dispatch(input) {
      const phase = input.frame.phase;
      calls.push(phase);
      return {
        originalMediaReceipt: { phase: phase === "complete" ? law.phase ?? phase : phase, result: phase === "complete" ? law.receipt : "accepted" },
        commit: phase === "complete" && law.commit ? { revision: 1 } : null,
      } as never;
    },
    async publish(result) {
      return result.originalMediaReceipt?.phase === "complete" && law.publication === "unavailable" ? "unavailable" : "applied";
    },
  });
  const result = await pickOriginalMedia(
    { loan, kind: 1, maximumFileBytes: 1000 }, exchange, async () => [file], () => true,
    () => ({ signal, progress() {}, finish() {} }),
    {
      async source() { return file; },
      submit() { calls.push("track holder"); },
      async refuse() { calls.push("release holder"); },
    },
  ).then(() => true, () => false);
  expect(result).toBe(law.success);
  expect(calls.indexOf("track holder")).toBeLessThan(calls.indexOf("complete"));
  expect(calls.filter(call => call === "release holder").length).toBe(law.release ? 1 : 0);
  if (law.release) expect(calls.indexOf("release holder")).toBeGreaterThan(calls.indexOf("complete"));
});
