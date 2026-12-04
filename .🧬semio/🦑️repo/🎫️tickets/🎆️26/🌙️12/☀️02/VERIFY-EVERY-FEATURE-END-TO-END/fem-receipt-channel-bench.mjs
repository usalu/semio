import { MessageChannel } from "node:worker_threads";
import { performance } from "node:perf_hooks";

const grant = { maximumItems: 1000000, maximumCopyBytes: 1000000, maximumCapacityBytes: 1000000, maximumReleaseBytes: 1000000, maximumDepth: 64 };
const count = 16384;
for (const size of [1, 16, 64]) {
  const { port1, port2 } = new MessageChannel();
  let epoch = 0n;
  port2.on("message", (batch) => {
    for (const receipt of batch) {
      if (receipt.input.epoch !== ++epoch || receipt.input.operation !== 1n) throw Error("order");
    }
    port2.postMessage(epoch);
  });
  let reply;
  port1.on("message", (value) => reply(value));
  const start = performance.now();
  for (let first = 0; first < count; first += size) {
    const batch = Array.from({ length: Math.min(size, count - first) }, (_, index) => ({ input: { operation: 1n, generation: 1n, epoch: BigInt(first + index + 1), grant }, spent: { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 }, workUnitsSpent: 0 }));
    const acknowledged = new Promise((resolve) => { reply = resolve; });
    port1.postMessage(batch);
    if (await acknowledged !== BigInt(first + batch.length)) throw Error("ack");
  }
  const ms = performance.now() - start;
  console.log(JSON.stringify({ runtime: "bun", count, size, ms: Math.round(ms * 100) / 100, receiptsPerSecond: Math.round(count * 1000 / ms) }));
  port1.close(); port2.close();
}
