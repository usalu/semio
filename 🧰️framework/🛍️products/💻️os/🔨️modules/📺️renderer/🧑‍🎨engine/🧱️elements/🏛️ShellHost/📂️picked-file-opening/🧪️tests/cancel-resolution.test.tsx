import * as React from "react";
import Ajv from "ajv";
import { createRoot } from "react-dom/client";
import { expect, test } from "vitest";
import { openPickedFileV1, type PickedFileFlowPortV1 } from "../🟦️.ts";
import fixture from "./cancel-resolution.json";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

for (const row of fixture.resolution) test(row.name, async () => {
  const mount = document.createElement("div"); document.body.append(mount);
  const root = createRoot(mount); let cancel = () => {}; let start!: () => void;
  let settle!: () => void; const held = new Promise<void>(resolve => { settle = resolve; });
  let work!: Promise<void>; let reached = ""; let busy = false; let attempt = 0; let finishes = 0; let imports = 0; let commits = 0;
  const routed = { kind: "routed", artifactRef: "fixture", resolution: {} } as const;
  function App() {
    const [outcome, setOutcome] = React.useState("idle");
    start = () => {
      const first = ++attempt === 1;
      const port: PickedFileFlowPortV1<string, { name: string }> = {
        select: async () => ({ name: "model.gltf" }),
        claim: () => { if (busy) return false; busy = true; return true; },
        release: () => { busy = false; },
        track: () => { const controller = new AbortController(); cancel = () => controller.abort(); return { signal: controller.signal, cancel, finish: () => { finishes++; }, progress: () => {} }; },
        route: async () => { if (first && row.stage === "route") { reached = "route"; await held; return { kind: "refused", reason: "format-unresolved" }; } return routed as never; },
        resolveOwner: async () => { if (first && row.stage === "owner") { reached = "owner"; await held; return null; } return "owner"; },
        importInto: async () => { imports++; return 7; },
        commit: async (_owner, _id, _task, adopt) => { commits++; adopt(); return true; },
        destroy: async () => {}, report: () => {}, notify: value => setOutcome(value.kind),
      };
      work = openPickedFileV1(port);
    };
    return <><button onClick={() => start()}>Open</button><button onClick={() => cancel()}>Cancel</button><output>{outcome}</output></>;
  }
  try {
    await React.act(async () => { root.render(<App />); });
    const [open, stop] = mount.querySelectorAll("button");
    await React.act(async () => { open!.click(); await Promise.resolve(); await Promise.resolve(); });
    expect(busy).toBe(true);
    expect(reached).toBe(row.stage);
    await React.act(async () => { if (row.cancel) stop!.click(); settle(); await work; });
    expect(mount.querySelector("output")!.textContent).toBe(row.expected);
    expect([busy, finishes, imports, commits]).toEqual([false, 1, 0, 0]);
    await React.act(async () => { open!.click(); await work; });
    expect(mount.querySelector("output")!.textContent).toBe("opened");
    expect([busy, finishes, imports, commits]).toEqual([false, 2, 1, 1]);
  } finally { settle(); await React.act(async () => { root.unmount(); }); mount.remove(); }
});

for (const phase of fixture.publication) test(phase.name, async () => {
  const started = Promise.withResolvers<void>();
  const gate = Promise.withResolvers<void>();
  const controller = new AbortController();
  const events: string[] = [];
  const port: PickedFileFlowPortV1<string, { name: string }> = {
    select: async () => ({ name: phase.file }),
    claim: () => true,
    release: () => { events.push("release"); },
    track: () => ({ signal: controller.signal, cancel: () => controller.abort(), finish: () => { events.push("finish"); }, progress() {} }),
    route: async () => ({ kind: "routed", artifactRef: "fixture", resolution: {} }) as never,
    resolveOwner: async () => phase.owner,
    importInto: async () => phase.instance,
    commit: async (_owner, _instance, task, adopt) => {
      events.push("commit");
      if (phase.adopted) { adopt(); events.push("adopt"); }
      task.signal.addEventListener("abort", () => { events.push("abort"); }, { once: true });
      started.resolve();
      await gate.promise;
      events.push("returned");
      task.signal.throwIfAborted();
      return phase.adopted;
    },
    destroy: async (_owner, instance) => {
      expect(instance).toBe(phase.instance);
      events.push("destroy");
    },
    report: () => {},
    notify: ({kind}) => { events.push(kind); },
  };
  const open = openPickedFileV1(port);
  await started.promise;
  controller.abort();
  try {
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(events).toEqual(phase.held);
  } finally { gate.resolve(); await open; }
  expect(events).toEqual(phase.released);
});


test(fixture.lateImport.name, async () => {
  const row = fixture.lateImport;
  expect(new Ajv().validate(fixture.lateImportSchema, row)).toBe(true);
  const entered = Promise.withResolvers<void>();
  const result = Promise.withResolvers<number>();
  const destroyed = Promise.withResolvers<void>();
  const controller = new AbortController();
  const events: string[] = [];
  let document = row.prior, busy = false, first = true;
  const port: PickedFileFlowPortV1<string, { name: string }> = {
    select: async () => ({ name: row.file }),
    claim: () => { if (busy) return false; busy = true; return true; },
    release: () => { busy = false; events.push("release"); },
    track: () => ({ signal: first ? controller.signal : new AbortController().signal, cancel: () => controller.abort(), finish: () => { events.push("finish"); }, progress() {} }),
    route: async () => ({ kind: "routed", artifactRef: "energy", resolution: {} }) as never,
    resolveOwner: async () => "energy",
    importInto: async () => { if (!first) return row.instance; entered.resolve(); return result.promise; },
    commit: async (_owner, _instance, _task, adopt) => { document = row.replacement; adopt(); return true; },
    destroy: async (_owner, instance) => { expect(instance).toBe(row.instance); events.push("destroy"); destroyed.resolve(); },
    report: () => {}, notify: outcome => { events.push(outcome.kind); },
  };
  const opening = openPickedFileV1(port);
  await entered.promise;
  controller.abort();
  expect(document).toBe(row.prior);
  await opening;
  result.resolve(row.instance);
  await destroyed.promise;
  expect(document).toBe(row.prior);
  expect(events).toEqual(row.cancelledEvents);
  expect(busy).toBe(false);
  first = false; events.length = 0;
  await openPickedFileV1(port);
  expect(document).toBe(row.replacement);
  expect(events).toEqual(row.recoveryEvents);
});
