import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { createInterface } from "node:readline";
import {
  acquirePartitionGroupV1, partitionGroupDigestV1, partitionGroupV1,
  readPartitionPinV1, releasePartitionPinV1, repinPartitionGroupV1,
} from "../../../🔀️partition/📌️retention/🟦️.ts";
import { sealedEntryOfV1 } from "../../../🟦️.ts";
import { groupWorldV1 } from "../../../🧪️tests/🧫️fixtures/🧲️group-world.ts";
import { withForegroundPromotionAdmissionV1 } from "../../🎫️admission/🟦️.ts";
import cases from "./cases.json" with { type: "json" };
import schema from "./🔣️.json" with { type: "json" };

test("promotion worker custody vectors use the neutral schema", () => {
  expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
});

test.each(cases)("$name", async row => {
  using oracle = new Database(":memory:");
  expect(oracle.query<{ pin: number }, [string, string, string]>(`
    SELECT ?1 IN ('current', 'previous') AND ?2 = 'none' AND ?3 = 'exact' AS pin
  `).get(row.generation, row.cancellation, row.binding)?.pin).toBe(+row.pin);

  const world = groupWorldV1({ keepPrevious: row.generation === "previous" ? 1 : 0 });
  const { root, policy } = world;
  const controller = new AbortController();
  const publish = (name: string) => {
    const group = partitionGroupV1(world.install("door", name, name), [world.install("kernel", name, name)]);
    const held = acquirePartitionGroupV1(root, "door", ["kernel"], group, policy);
    expect(held.committed).toBe(true);
    releasePartitionPinV1(root, held.token, policy);
    return group;
  };

  let child: ReturnType<typeof spawn> | undefined;
  let closed: Promise<unknown[]> | undefined;
  let received: ReturnType<typeof repinPartitionGroupV1>;
  try {
    const original = publish("original");
    const digest = partitionGroupDigestV1(original);
    if (row.cancellation === "before-start") controller.abort();
    if (!controller.signal.aborted) {
      child = spawn(process.execPath, [
        fileURLToPath(new URL("./worker.ts", import.meta.url)), root, digest, String(policy.keepPrevious),
      ], { cwd: root, shell: false, windowsHide: true, stdio: ["pipe", "pipe", "inherit"] });
      closed = once(child, "close");
      const lines = createInterface({ input: child.stdout! });
      const line = await lines[Symbol.asyncIterator]().next();
      expect(line.done).toBe(false);
      lines.close();
      const worker = JSON.parse(line.value) as { root: string; digest: string; owner: number; token: string };
      expect(worker).toMatchObject({ root, digest, owner: child.pid });
      expect(readPartitionPinV1(root, worker.token, policy)).toEqual(original);

      const settled = await withForegroundPromotionAdmissionV1(root, ["door", "kernel"], {
        policy, signal: AbortSignal.timeout(1000), since: Date.now(), demanding: true, waiting: () => {},
      }, () => undefined, async () => child!.exitCode === null);
      expect(settled).toBe(true);

      if (row.cancellation === "while-alive") {
        controller.abort();
        child.kill();
      } else {
        child.stdin!.end();
      }
      const [status] = await closed;
      expect(readPartitionPinV1(root, worker.token, policy)).toBeUndefined();
      if (row.cancellation === "after-close") controller.abort();

      if (status === 0 && !controller.signal.aborted) {
        const competing = row.generation === "previous" || row.generation === "evicted" ? publish("competing") : undefined;
        if (row.generation === "damaged") {
          rmSync(sealedEntryOfV1(root, "door", policy).snapshot(original.door.digest));
        }
        const receipt = {
          root: row.binding === "wrong-root" ? join(root, "other") : worker.root,
          digest: row.binding === "wrong-digest" ? partitionGroupDigestV1(competing!) : worker.digest,
          owner: row.binding === "wrong-owner" ? process.pid : worker.owner,
        };
        if (receipt.root === root && receipt.digest === digest && receipt.owner === child.pid) {
          received = repinPartitionGroupV1(root, receipt.digest, policy);
        }
      }
    }
    expect(received !== undefined).toBe(row.pin);
    if (received) {
      expect(partitionGroupDigestV1(received.group)).toBe(digest);
      expect(readPartitionPinV1(root, received.token, policy)).toEqual(original);
    }
  } finally {
    if (received) releasePartitionPinV1(root, received.token, policy);
    if (child && child.exitCode === null && child.signalCode === null) child.kill();
    await closed;
    world.dispose();
  }
}, 5000);
