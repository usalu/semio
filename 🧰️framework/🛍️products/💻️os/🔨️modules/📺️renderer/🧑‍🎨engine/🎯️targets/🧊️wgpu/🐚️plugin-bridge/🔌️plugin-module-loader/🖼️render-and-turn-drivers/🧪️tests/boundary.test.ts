import { expect, test } from "bun:test";
import Ajv from "ajv";
import vectors from "./boundary-vectors.json" with { type: "json" };
import { createWgpuIngressBoundariesV1 } from "../boundary.ts";

test("only matching cancellation crosses an acknowledged owner boundary", async () => {
  expect(new Ajv().validate({ type: "array", items: { type: "object", required: ["name", "sameOwner", "expected"], properties: { name: { type: "string" }, sameOwner: { type: "boolean" }, expected: { type: "array", items: { type: "string" } } } } }, vectors)).toBe(true);
  for (const vector of vectors) {
    const queue = createWgpuIngressBoundariesV1();
    const log: string[] = [];
    const owner = {};
    const lease = queue.open("actor", owner);
    const pending = queue.enqueue("actor", vector.sameOwner ? owner : {}, async () => { log.push("cancel"); return ["cancel-reply"]; }, () => log.push("wake"));
    log.push("original-ack");
    await lease.drain();
    log.push("original");
    expect(log).toEqual(vector.expected);
    if (pending) expect(await pending).toEqual(["cancel-reply"]);
    lease.close();
  }
});
