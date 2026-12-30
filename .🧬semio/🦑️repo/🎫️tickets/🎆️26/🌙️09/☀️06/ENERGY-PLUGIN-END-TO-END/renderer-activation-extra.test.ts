import {expect, test} from "bun:test";
import {SharedRequestActivation} from "./🟦️.ts";

test("late successful deferred birth is discarded before normal replacement", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), modes:string[] = [];
  let cancels = 0; const started = Promise.withResolvers<void>();
  const shared = new SharedRequestActivation<string, undefined>((_, mode) => { modes.push(mode); if (modes.length === 2) started.resolve(); return modes.length === 1 ? first.promise : second.promise; }, () => { cancels++; });
  const deferred = shared.ensure(undefined, undefined, "deferred"), normal = shared.ensure(undefined, undefined, "normal");
  first.resolve("stale");
  await started.promise;
  second.resolve("current");
  expect(await Promise.all([deferred, normal])).toEqual(["current", "current"]);
  expect(modes).toEqual(["deferred", "normal"]);
  expect(cancels).toBe(2);
  expect(await shared.retire()).toBe("current");
});

test("retirement promptly rejects active claimants while owning late birth", async () => {
  const first = Promise.withResolvers<string>(); let cancels = 0;
  const shared = new SharedRequestActivation<string>(() => first.promise, () => { cancels++; });
  const pending = shared.ensure(), retirement = shared.retire();
  await expect(pending).rejects.toThrow("request-activation.retired");
  expect(cancels).toBe(1);
  first.resolve("actor");
  expect(await retirement).toBe("actor");
  expect(cancels).toBe(1);
  await expect(shared.ensure()).rejects.toThrow("request-activation.retired");
});

test("a deferred waiter may cancel after supersession without cancelling the normal owner", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), controller = new AbortController();
  const modes:string[]=[];let cancels=0; const started = Promise.withResolvers<void>();
  const shared = new SharedRequestActivation<string>((_, mode) => {modes.push(mode);if(modes.length===2)started.resolve();return modes.length===1?first.promise:second.promise;},()=>{cancels++;});
  const deferred = shared.ensure(controller.signal, undefined, "deferred").catch(()=>"cancelled");
  const normal = shared.ensure();
  controller.abort();
  first.resolve("stale");
  expect(await deferred).toBe("cancelled");
  await started.promise;
  second.resolve("current");
  expect(await normal).toBe("current");
  expect(cancels).toBe(2);
});
