import { expect, test } from "bun:test";
import { retireDirectoryWithWorkerV1 } from "./directory-retirement.ts";

test("the captured worker is given to the directory owner before termination", async () => {
  const calls: string[] = [], worker = { terminate: () => { calls.push("terminate"); } }, owner = {};
  const pending = retireDirectoryWithWorkerV1(worker, owner, undefined, async (received, target) => {
    expect(received).toBe(owner);
    expect(target).toBe(worker);
    calls.push("close");
  });
  await pending;
  expect(calls).toEqual(["close", "terminate"]);
});
