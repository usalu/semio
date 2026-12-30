import { expect, it, vi } from "vitest";
import { SharedRequestActivation } from "../🟦️.ts";
import cases from "./sharing.json";

it.each(cases)("shares activation across callers when $abort cancel", async ({abort, waiting, cancellations}) => {
  const opening = Promise.withResolvers<string>();
  const start = vi.fn((_capability: string) => opening.promise);
  const cancel = vi.fn(() => opening.reject(new Error("cancelled")));
  const shared = new SharedRequestActivation(start, cancel);
  const inputs = [new AbortController(), new AbortController()];
  const results = Promise.allSettled(inputs.map((input, i) => shared.ensure(input.signal, String(i))));
  inputs.slice(0, abort).forEach(input => input.abort());
  expect(cancel).toHaveBeenCalledTimes(cancellations);
  opening.resolve("actor");
  const settled = await results;
  expect(settled.filter(row => row.status === "fulfilled")).toHaveLength(waiting);
  for (const row of settled.slice(0, abort)) expect(row).toMatchObject({status:"rejected",reason:{name:"AbortError"}});
  if (waiting) expect(await shared.ensure(undefined, "another")).toBe("actor");
  expect(start).toHaveBeenCalledTimes(1);
  expect(start).toHaveBeenCalledWith("0", "normal");
  expect(await shared.retire()).toBe(waiting ? "actor" : undefined);
});

it("retries a failed open and refuses a retired handle", async () => {
  const start = vi.fn().mockRejectedValueOnce(new Error("offline")).mockResolvedValue("online");
  const shared = new SharedRequestActivation(start, vi.fn());
  await expect(shared.ensure(AbortSignal.abort())).rejects.toMatchObject({name:"AbortError"});
  expect(start).not.toHaveBeenCalled();
  await expect(shared.ensure()).rejects.toThrow("offline");
  expect(await shared.ensure()).toBe("online");
  expect(await shared.retire()).toBe("online");
  await expect(shared.ensure()).rejects.toThrow();
});

it("retires an opening actor without leaving a caller waiting for the registry", async () => {
  const opening = Promise.withResolvers<string>();
  const cancel = vi.fn();
  const shared = new SharedRequestActivation(() => opening.promise, cancel);
  const result = expect(shared.ensure()).rejects.toThrow();
  const retired = shared.retire();
  await result;
  expect(cancel).toHaveBeenCalledTimes(1);
  opening.resolve("late");
  expect(await retired).toBe("late");
});

it("can cancel a retry while the abandoned open drains", async () => {
  const opening = Promise.withResolvers<string>();
  const start = vi.fn(() => opening.promise);
  const shared = new SharedRequestActivation(start, vi.fn());
  for (let i = 0; i < 2; i++) {
    const input = new AbortController();
    const result = expect(shared.ensure(input.signal)).rejects.toMatchObject({name:"AbortError"});
    input.abort();
    await result;
  }
  expect(start).toHaveBeenCalledTimes(1);
  opening.reject(new Error("cancelled"));
  await shared.retire();
}, 1500);
