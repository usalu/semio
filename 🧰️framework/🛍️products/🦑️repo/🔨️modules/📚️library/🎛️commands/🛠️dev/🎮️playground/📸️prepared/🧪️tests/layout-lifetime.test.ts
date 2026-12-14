import { expect, test } from "bun:test";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import { withPreparedLayoutBrowserLifetimeV1 } from "../🤝️layout-browser/🟦️.ts";

const hubOrigin = "http://127.0.0.1:6217";
const ready = async () => {};
const fixture = <T>(run: (control: ReturnType<typeof createIssuedResourceControlV1>) => Promise<T>) =>
  withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "test:layout-lifetime", maximumElapsedMilliseconds: 5000 }, {}, Date.now()), invocation =>
    run(createIssuedResourceControlV1(invocation, "test:layout-lifetime", 0)));

test("prepared browser work admits one listener after Hub readiness", () => fixture(async control => {
  const events: string[] = [];
  await withPreparedLayoutBrowserLifetimeV1(control, async (owner, start) => {
    expect(owner).toBe(control);
    expect(() => start("http://localhost:6217", ready)).toThrow("Canonical loopback Layout Hub origin required");
    events.push("Hub ready");
    const running = start(hubOrigin, ready);
    expect(() => start(hubOrigin, ready)).toThrow("One prepared Layout listener required");
    await running;
    events.push("Hub joined");
  }, async (origin, body, phase) => {
    expect(origin).toBe(hubOrigin);
    expect(body).toBe(ready);
    expect(phase.signal.aborted).toBe(false);
    events.push("Layout served");
  });
  expect(events).toEqual(["Hub ready", "Layout served", "Hub joined"]);
}));

test("a failing Hub owner cancels and joins its started Layout child", () => fixture(async control => {
  const failure = Error("Hub stopped");
  const events: string[] = [];
  let started!: () => void;
  const serving = new Promise<void>(resolve => { started = resolve; });
  await expect(withPreparedLayoutBrowserLifetimeV1(control, async (_owner, start) => {
    void start(hubOrigin, ready);
    await serving;
    throw failure;
  }, async (_origin, _ready, phase) => {
    started();
    try {
      if (!phase.signal.aborted) await new Promise<void>(resolve => phase.signal.addEventListener("abort", () => resolve(), { once: true }));
      phase.signal.throwIfAborted();
    } finally {
      events.push("Layout joined");
    }
  })).rejects.toThrow(failure.message);
  expect(events).toEqual(["Layout joined"]);
}));
