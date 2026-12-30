import { expect, test } from "bun:test";
import { checkpointWorkerOverlayV1 } from "./ifc-checkpoint-worker-overlay";

test("real worker dispatch requires scoped observation and cancellation", async () => {
  const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts").text();
  const next = checkpointWorkerOverlayV1(source);
  expect(next).toContain('request.kind === "checkpoint-observe"');
  expect(next).toContain('request.kind === "checkpoint-cancel"');
  expect(next).toContain('case "checkpoint-observe":');
  expect(next).toContain('case "checkpoint-cancel":');
  expect(() => checkpointWorkerOverlayV1(next)).toThrow();
});

test("virtual dispatch reaches only the matched observation handler", async () => {
  const source = checkpointWorkerOverlayV1(await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts").text());
  const start = source.indexOf('    case "checkpoint-observe":');
  const end = source.indexOf('    case "document-settle":', start);
  expect(start).toBeGreaterThan(0);
  expect(end).toBeGreaterThan(start);
  const calls: string[] = [];
  const dispatch = new Function("request", "observeCheckpointForRoleV1", "cancelCheckpointForRoleV1", 'switch (request.kind) {\n' + source.slice(start, end) + '\n}');
  dispatch({kind:"checkpoint-observe"}, () => calls.push("observe"), () => calls.push("cancel"));
  dispatch({kind:"checkpoint-cancel"}, () => calls.push("observe"), () => calls.push("cancel"));
  dispatch({kind:"unrelated"}, () => calls.push("observe"), () => calls.push("cancel"));
  expect(calls).toEqual(["observe", "cancel"]);
});
