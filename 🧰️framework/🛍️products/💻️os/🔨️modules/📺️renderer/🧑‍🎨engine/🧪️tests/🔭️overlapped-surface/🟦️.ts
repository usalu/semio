/** 🔭️ A successor prepared while the predecessor stays live commits only the delta, and every refusal keeps the predecessor. */
import { expect,it } from "vitest";
import fixture from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🔭️overlapped-surface/🧪️tests/🧫️fixtures/🔣️.json";
import { runSessionAppSwitchV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { prepareOverlappedSurfaceV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🔭️overlapped-surface/🟦️.ts";

type Law = (typeof fixture.cases)[number] & { failure?: string; staleAfter?: string; edited?: boolean; abort?: boolean; prepared?: boolean };
const ports = (law: Law,events: string[],state: { current: boolean; target: unknown; attached: boolean }) => {
  const step = async (name: string) => {
    events.push(name);
    if (law.failure === name) throw new Error(name);
    if (law.staleAfter === name) state.current = false;
  };
  let captures = 0;
  return {
    current: () => state.current,
    capture: async () => { captures += 1; await step(captures === 1 ? "capture" : "recapture"); return captures === 1 || !law.edited ? fixture.first : fixture.last; },
    same: (before: number[],after: number[]) => JSON.stringify(before) === JSON.stringify(after),
    create: async () => { await step("create"); return 17; },
    restore: async (id: number,archive: number[]) => { expect(id).toBe(17); await step("restore"); state.target = [...archive]; },
    reconcile: async (id: number,archive: number[]) => { expect(id).toBe(17); await step("reconcile"); state.target = [...archive]; },
    attach: async (id: number) => { expect(id).toBe(17); await step("attach"); state.attached = true; },
    release: async (id: number) => { expect(id).toBe(17); events.push("release"); state.attached = false; state.target = null; },
  };
};
for (const law of fixture.cases as Law[]) it(law.name,async () => {
  const events: string[] = [];
  const state = { current: true,target: null as unknown,attached: false };
  const preparing = prepareOverlappedSurfaceV1(ports(law,events,state));
  if (law.prepared === false) {
    await expect(preparing).rejects.toBeInstanceOf(Error);
  } else {
    const prepared = await preparing;
    expect(prepared.surface).toBe(17);
    if (law.abort === true) await prepared.abort();
    else if (law.ready) {
      expect(await prepared.commit()).toBe(17);
      expect(state.target).toEqual(law.edited === true ? fixture.last : fixture.first);
      expect(state.attached).toBe(true);
    } else await expect(prepared.commit()).rejects.toBeInstanceOf(Error);
  }
  expect(events).toEqual(law.events);
  if (!law.ready) { expect(state.attached).toBe(false); expect(state.target).toBeNull(); }
});

it("keeps the predecessor interactive through the whole background preparation and publishes only at the end",async () => {
  const live = { pluginId: "fem",instanceId: 1,app: { id: "editor" },viewState: {} };
  let session = live;
  const events: string[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  const prepared = prepareOverlappedSurfaceV1({
    ...ports({ name: "live" } as Law,events,{ current: true,target: null,attached: false }),
    current: () => session === live,
    restore: async () => { events.push("restore"); await pending; },
  });
  let ready = false;
  void prepared.then(() => { ready = true; });
  await new Promise(resolve => setTimeout(resolve,0));
  expect(ready).toBe(false);
  expect(session).toBe(live);
  release();
  const successor = await prepared;
  const outcome = await runSessionAppSwitchV1({
    session,
    resolveApp: () => ({ id: "viewer" }),
    appId: app => app.id,
    quiesce: async () => ({ settled: true,pending: 0 }),
    seal: () => { events.push("seal"); },
    unseal: () => { events.push("unseal"); },
    createInstance: async () => successor.commit(),
    retire: async () => { events.push("retire"); },
    defaultViewState: () => ({}),
    publish: next => { events.push("publish"); session = next; },
    seedLayout: () => {},
    refresh: async () => {},
  },{ pluginId: "fem",appId: "viewer" });
  expect(outcome.status).toBe("switched");
  expect(session.instanceId).toBe(17);
  expect(events.slice(events.indexOf("seal"))).toEqual(["seal","recapture","attach","retire","publish"]);
});

const harness = (events: string[],overrides: Record<string,unknown> = {}) => {
  let session = { pluginId: "fem",instanceId: 1,app: { id: "editor" },viewState: {} };
  return {
    read: () => session,
    ports: {
      session,
      resolveApp: () => ({ id: "viewer" }),
      appId: (app: { id: string }) => app.id,
      quiesce: async () => ({ settled: true,pending: 0 }),
      seal: () => { events.push("seal"); },
      unseal: () => { events.push("unseal"); },
      createInstance: async () => { events.push("create"); return 2; },
      retire: async () => { events.push("retire"); },
      defaultViewState: () => ({}),
      publish: (next: typeof session) => { events.push(`publish:${next.instanceId}`); session = next; },
      seedLayout: () => {},
      refresh: async () => {},
      trace: (step: string) => { events.push(`trace:${step}`); },
      ...overrides,
    },
  };
};

it("creates and publishes a successor when the runtime has no in-place role command",async () => {
  const events: string[] = [];
  const { ports,read } = harness(events);
  const outcome = await runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "viewer" });
  expect(outcome.status).toBe("switched");
  expect(read().instanceId).toBe(2);
  expect(read().app.id).toBe("viewer");
  expect(events.filter(event => !event.startsWith("trace:"))).toEqual(["seal","create","retire","publish:2"]);
});

it("switches declared co-resident roles in place: one command, no seal, no create, no retire, same instance",async () => {
  const events: string[] = [];
  const { ports,read } = harness(events,{
    inPlace: () => true,
    switchInPlace: async () => { events.push("command"); },
    createInstance: async () => { throw new Error("must not create"); },
  });
  const outcome = await runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "viewer" });
  expect(outcome.status).toBe("switched");
  expect(read().instanceId).toBe(1);
  expect(read().app.id).toBe("viewer");
  expect(events.filter(event => !event.startsWith("trace:"))).toEqual(["command","publish:1"]);
});

it("leaves the session untouched when the single in-place command is refused",async () => {
  const events: string[] = [];
  const { ports,read } = harness(events,{ inPlace: () => true,switchInPlace: async () => { throw new Error("role-switch.refused"); } });
  await expect(runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "viewer" })).rejects.toThrow("role-switch.refused");
  expect(read().app.id).toBe("editor");
  expect(events).not.toContain("seal");
  expect(events.some(event => event.startsWith("publish"))).toBe(false);
});

it("keeps the predecessor and creates no successor when it will not go quiet",async () => {
  const events: string[] = [];
  const { ports,read } = harness(events,{ quiesce: async () => ({ settled: false,pending: 2 }) });
  const outcome = await runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "viewer" });
  expect(outcome.status).toBe("draining");
  expect(read().app.id).toBe("editor");
  expect(events.filter(event => !event.startsWith("trace:"))).toEqual([]);
});

it("unseals the predecessor when successor creation is refused",async () => {
  const events: string[] = [];
  const { ports,read } = harness(events,{ createInstance: async () => { throw new Error("attach refused"); } });
  await expect(runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "viewer" })).rejects.toThrow("attach refused");
  expect(read().app.id).toBe("editor");
  expect(events.filter(event => !event.startsWith("trace:"))).toEqual(["seal","unseal"]);
});

it("does not create when the request names the mounted app",async () => {
  const events: string[] = [];
  const { ports } = harness(events,{ resolveApp: () => ({ id: "editor" }),createInstance: async () => { throw new Error("must not create"); } });
  expect((await runSessionAppSwitchV1(ports as never,{ pluginId: "fem",appId: "editor" })).status).toBe("unchanged");
});

