/** ✋️ Law: a key that waits for the release runs after the held press ended, however it ended, and at once without a press. */
import { expect, test } from "bun:test";
import snapshot from "./snapshot-abort.json";
import { createGestureSampleLaneV1, registerGestureLaneV1, registerHeldReleaseSourceV1, runAfterReleaseV1 } from "../../🟦️.ts";

for (const ends of ["end", "cancel", "drop"] as const) {
  test(`a waiting key runs after the press ${ends}s`, async () => {
    const root = {};
    const order: string[] = [];
    const lane = createGestureSampleLaneV1<number, null>({ send: (item) => void order.push(item.phase) });
    const unregister = registerGestureLaneV1(root, lane);
    lane.begin(1, 0, null);
    const done = runAfterReleaseV1(root, async () => void order.push("key"));
    await Promise.resolve();
    expect(order).toEqual(["begin"]);
    if (ends === "end") lane.end(1, null);
    else if (ends === "cancel") lane.cancel(null);
    else lane.drop();
    await done;
    expect(order.at(-1)).toBe("key");
    await runAfterReleaseV1(root, async () => void order.push("free"));
    expect(order.at(-1)).toBe("free");
    unregister();
  });
}

test("interpreter release sources are scoped and removed", async () => {
  const root = {}, other = {}, held = Promise.withResolvers<void>();
  const order: string[] = [];
  const unregister = registerHeldReleaseSourceV1(root, () => held.promise);
  const waiting = runAfterReleaseV1(root, async () => void order.push("root"));
  await runAfterReleaseV1(other, async () => void order.push("other"));
  expect(order).toEqual(["other"]);
  unregister();
  held.resolve();
  await waiting;
  await runAfterReleaseV1(root, async () => void order.push("free"));
  expect(order).toEqual(["other", "root", "free"]);
});

test("two independent registrations of one release source retain separate owners", async () => {
  const root = {}, held = Promise.withResolvers<void>();
  const order: string[] = [];
  let active = true;
  const source = () => active ? held.promise : null;
  const first = registerHeldReleaseSourceV1(root, source);
  const second = registerHeldReleaseSourceV1(root, source);
  first();
  const waiting = runAfterReleaseV1(root, async () => void order.push("key"));
  await Promise.resolve();
  expect(order).toEqual([]);
  active = false;
  held.resolve();
  await waiting;
  second();
  expect(order).toEqual(["key"]);
});

for (const row of snapshot.cases) test(`an export cancelled ${row.name} never reads a snapshot`, async () => {
  const root = {}, held = Promise.withResolvers<void>(), controller = new AbortController();
  const order: string[] = [];
  let reads = 0;
  const retire = registerHeldReleaseSourceV1(root, () => { reads++; return held.promise; });
  if (row.preAborted) controller.abort(row.reason);
  const waiting = runAfterReleaseV1(root, async () => { order.push("snapshot"); }, controller.signal).then(
    () => ({ status: "resolved" }), reason => ({ status: "aborted", reason }),
  );
  if (!row.preAborted) {
    await Promise.resolve();
    controller.abort(row.reason);
  }
  try {
    const nextTurn = new Promise(resolve => setTimeout(resolve, 0, { status: "waiting" }));
    expect(await Promise.race([waiting, nextTurn])).toEqual({ status: "aborted", reason: row.reason });
  } finally { retire(); held.resolve(); }
  await waiting;
  await runAfterReleaseV1(root, async () => { order.push("next"); });
  expect(order).toEqual(["next"]);
  expect(reads).toBe(row.preAborted ? 0 : 1);
});
