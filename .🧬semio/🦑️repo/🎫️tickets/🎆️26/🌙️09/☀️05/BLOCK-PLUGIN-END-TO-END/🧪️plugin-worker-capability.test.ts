import { expect, test } from "bun:test";
import { z } from "zod";
import { ensurePluginWorkerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
import input from "./🔣️plugin-worker-capability.json" with { type: "json" };

const fixture = z.object({
  workerUrl: z.string().startsWith("/"),
  capability: z.string().min(1),
  accepted: z.literal(true),
  rejected: z.string(),
}).parse(input);

function worker(acknowledgement: boolean | string) {
  return {
    postMessage(request: string, [reply]: [MessagePort]) {
      expect(request).toBe(fixture.capability);
      reply.postMessage(acknowledgement);
    },
  };
}

test("hub module storage waits for a controlling worker's capability acknowledgement", async () => {
  const calls: unknown[] = [];
  let controller: ReturnType<typeof worker> | null = null;
  const container = {
    get controller() { return controller; },
    ready: Promise.resolve(),
    async register(url: string, options: { type: "module"; scope: string }) {
      calls.push({ url, options });
      controller = worker(fixture.accepted);
    },
    addEventListener() {},
  };
  await ensurePluginWorkerV1(container, fixture.workerUrl, 1000);
  await ensurePluginWorkerV1(container, fixture.workerUrl, 1000);
  expect(calls).toEqual([{ url: fixture.workerUrl, options: { type: "module", scope: "/" } }]);

  const rejected = { ...container, controller: worker(fixture.rejected) };
  await expect(ensurePluginWorkerV1(rejected, fixture.workerUrl, 100)).rejects.toThrow("did not take control");
  expect(calls).toHaveLength(1);
});
