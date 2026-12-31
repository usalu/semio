/** 🧩️ The host→guest contributions push as an OWNED unit, driven by the language-neutral fixture
 * `🛠️ShellHelpers/🧫️fixtures/🧩️contributions-push/🔣️.json`.
 *
 * 🏁️ The unit used to await a guest document read to cut the pack by operator reachability, and every
 * refresh that started a push was superseded inside that read (measured live on 2026-09-12: 45 s of
 * console with zero contributions lines, ticket 26/09/09/PROCEDURAL-3D-END-TO-END). The pack is now a
 * function of the receiver's `consumes` row and the loaded closure, so the laws are about the UNIT:
 * overlapping refreshes join one crossing and exactly one `setContributions` crosses per
 * `(instanceId, content)`. */

import { describe, expect, it } from "vitest";
import { decodePackValue, encodePackValue } from "@semio-tech/framework/packs";
import { encodeAppCommand } from "@semio-tech/framework/app-channel";
import { encodeAppCommandInvocation } from "../../🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts";
import { inspectEncodedAppCommand } from "../../🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import { type AppDefinition } from "@semio-tech/framework";
import { appContributionCommandV1, contributionCommandArgumentsV1, hostedContributionReceiversV1 } from "../../🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";
import workshopWire from "./workshop-wire.json";
import { contributionRevisionV1, createContributionsPublisher, type ContributionsPublishOutcome, type ContributionsSessionKey } from "../../🧱️elements/🛠️ShellHelpers/🧩️contributions/🟦️.ts";
import fixture from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🧩️contributions-push/🔣️.json";

type Scenario = (typeof fixture.scenarios)[number] & { readonly retireInstanceId?: number; readonly nextInstanceId?: number };

type Environment = { readonly generation: string };

/** 🧪️ One run of the unit against a guest crossing the test holds open by hand, so "a refresh starts
 * while the first crossing is in flight" is a state the law reaches deterministically. */
function harness(scenario: Scenario) {
  const pushes: { readonly instanceId: number; readonly json: string }[] = [];
  let releaseCrossing: (() => void) | undefined;
  const crossingGate = new Promise<void>((resolve) => {
    releaseCrossing = resolve;
  });
  const publisher = createContributionsPublisher<Environment>({
    registryGeneration: (environment) => environment.generation,
    buildPack: () => (scenario.packEmpty ? "[]" : fixture.pack),
    install: async (session, json) => {
      pushes.push({ instanceId: session.instanceId, json });
      if (scenario.overlapping) await crossingGate;
    },
  });
  return { publisher, pushes, releaseCrossing: () => releaseCrossing?.() };
}

const sessionKey = (instanceId: number): ContributionsSessionKey => ({ ...fixture.session, instanceId });
const environment: Environment = { generation: "boot" };

describe("contributions push unit", () => {
  for (const scenario of fixture.scenarios as readonly Scenario[]) {
    it(scenario.id, async () => {
      const { publisher, pushes, releaseCrossing } = harness(scenario);
      const outcomes: ContributionsPublishOutcome[] = [];
      if (scenario.overlapping) {
        const runs = Array.from({ length: scenario.refreshes }, () => publisher.publish(sessionKey(fixture.session.instanceId), environment));
        releaseCrossing();
        outcomes.push(...(await Promise.all(runs)));
      } else if (scenario.retireInstanceId !== undefined) {
        outcomes.push(await publisher.publish(sessionKey(fixture.session.instanceId), environment));
        publisher.retire(sessionKey(scenario.retireInstanceId));
        outcomes.push(await publisher.publish(sessionKey(scenario.nextInstanceId!), environment));
      } else {
        for (let index = 0; index < scenario.refreshes; index++) outcomes.push(await publisher.publish(sessionKey(fixture.session.instanceId), environment));
      }
      expect(pushes.length, `setContributions crossings for ${scenario.id}`).toBe(scenario.expected.pushes);
      expect(pushes.map((entry) => `${entry.instanceId}::PACK`)).toEqual(scenario.expected.installed);
      expect(outcomes.map((outcome) => outcome.status)).toEqual(scenario.expected.outcomes);
      for (const push of pushes) expect(push.json).toBe(fixture.pack);
    });
  }

  it("keeps the deliveries of two programs that share an instance number apart", async () => {
    const publisher = createContributionsPublisher<Environment>({ registryGeneration: ({ generation }) => generation, buildPack: ({ pluginId }) => JSON.stringify([pluginId]), install: async () => {} });
    const first = sessionKey(1), second = { ...sessionKey(1), pluginId: "process" };
    expect((await publisher.publish(first, environment)).status).toBe("installed");
    expect((await publisher.publish(second, environment)).status).toBe("installed");
    expect([publisher.installedFor(first), publisher.installedFor(second)]).toEqual([JSON.stringify([first.pluginId]), JSON.stringify([second.pluginId])]);
    publisher.retire(second);
    expect([publisher.installedFor(first), publisher.installedFor(second)]).toEqual([JSON.stringify([first.pluginId]), null]);
    expect((await publisher.publish(first, environment)).status).toBe("unchanged");
  });

  it("gives a reloaded manifest a new revision, so an updated extension is pushed again", () => {
    const loaded = { version: "1" };
    const reloaded = { version: "1" };
    expect(contributionRevisionV1(loaded)).toBe(contributionRevisionV1(loaded));
    expect(contributionRevisionV1(reloaded)).not.toBe(contributionRevisionV1(loaded));
  });

  it("pushes the empty pack after the last contribution was removed", async () => {
    const pushes: string[] = [];
    const installed: { receiver: { pluginId: string; appId: string; instanceId: number }; json: string }[] = [];
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: ({ generation }) => generation,
      buildPack: (_session, { generation }) => (generation === "boot" ? fixture.pack : "[]"),
      install: async (_session, json) => { pushes.push(json); },
      onInstalled: (session, json) => installed.push({ receiver: { pluginId: session.pluginId, appId: session.appId, instanceId: session.instanceId }, json }),
      onRetired: (receiver) => installed.push({ receiver, json: "[]" }),
    });
    const session = sessionKey(1);
    expect((await publisher.publish(session, { generation: "boot" })).status).toBe("installed");
    expect((await publisher.publish(session, { generation: "removed" })).status).toBe("installed");
    expect(pushes).toEqual([fixture.pack, "[]"]);
    expect(installed).toEqual([{ receiver: { pluginId: session.pluginId, appId: session.appId, instanceId: session.instanceId }, json: fixture.pack }, { receiver: { pluginId: session.pluginId, appId: session.appId, instanceId: session.instanceId }, json: "[]" }]);
    publisher.retire({ pluginId: session.pluginId, instanceId: session.instanceId });
    expect(installed.at(-1)).toEqual({ receiver: { pluginId: session.pluginId, appId: session.appId, instanceId: session.instanceId }, json: "[]" });
  });

  it("cuts the pack once per registry generation and re-cuts when it moves", async () => {
    let cuts = 0;
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: (environment) => environment.generation,
      buildPack: () => {
        cuts += 1;
        return fixture.pack;
      },
      install: async () => {},
    });
    expect((await publisher.publish(sessionKey(1), { generation: "boot" })).status).toBe("installed");
    expect((await publisher.publish(sessionKey(1), { generation: "boot" })).status).toBe("unchanged");
    expect((await publisher.publish(sessionKey(1), { generation: "one-plugin-more" })).status).toBe("unchanged");
    expect(cuts).toBe(2);
    expect(publisher.installedFor(sessionKey(1))).toBe(fixture.pack);
  });

  it("cuts distinct packs for the apps and declared topics under one plugin generation", async () => {
    const cuts: number[] = [];
    const fixtureScope = fixture.scopedPacks;
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: ({ generation }) => generation,
      buildPack: ({ instanceId }) => {
        cuts.push(instanceId);
        return JSON.stringify([instanceId]);
      },
      install: async () => {},
    });
    for (const session of fixtureScope.input) {
      expect((await publisher.publish({ ...sessionKey(session.instanceId), ...session }, environment)).status).toBe("installed");
    }
    expect(cuts).toEqual(fixtureScope.cutIndices.map((index) => fixtureScope.input[index]!.instanceId));
    expect(publisher.installedFor({ ...sessionKey(0), ...fixtureScope.input[2]! })).toBe(publisher.installedFor({ ...sessionKey(0), ...fixtureScope.input[0]! }));
  });

  it("releases the prior generation of a receiver's scoped pack", async () => {
    const cuts: string[] = [];
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: ({ generation }) => generation,
      buildPack: (_, { generation }) => { cuts.push(generation); return JSON.stringify([generation]); },
      install: async () => {},
    });
    for (const generation of fixture.scopedPacks.generationOrder) {
      expect((await publisher.publish(sessionKey(1), { generation })).status).toBe("installed");
    }
    expect(cuts).toEqual(fixture.scopedPacks.generationOrder);
  });

  it("shares the guest failure with overlapping refreshes before accepting a retry", async () => {
    const law = fixture.joinedFailure;
    const gate = Promise.withResolvers<void>();
    let attempts = 0;
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: ({ generation }) => generation,
      buildPack: () => fixture.pack,
      install: async () => { if (++attempts === 1) await gate.promise; },
    });
    const key = sessionKey(fixture.session.instanceId);
    const first = publisher.publish(key, environment);
    const joined = publisher.publish(key, environment);
    gate.reject(new Error(law.reason));
    const settled = await Promise.all([first, joined]);
    expect(settled).toEqual([{ status: "failed", reason: law.reason }, { status: "failed", reason: law.reason }]);
    const retry = await publisher.publish(key, environment);
    expect([...settled, retry].map(result => result.status)).toEqual(law.statuses);
    expect(attempts).toBe(law.attempts);
  });

  it("delivers replacement content in request order across a failed crossing", async () => {
    const gate = Promise.withResolvers<void>();
    const observed: string[] = [];
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: ({ generation }) => generation,
      buildPack: (_, { generation }) => generation,
      install: async (_, pack) => {
        observed.push(pack);
        if (observed.length === 1) await gate.promise;
      },
    });
    const key = sessionKey(fixture.session.instanceId);
    const changes = ["first", "second", "first"];
    const runs = changes.map(generation => publisher.publish(key, { generation }));
    gate.reject(new Error(fixture.joinedFailure.reason));
    const results = await Promise.all(runs);
    expect(observed).toEqual(changes);
    expect(results.map(result => result.status)).toEqual(["failed", "installed", "installed"]);
    expect(publisher.installedFor(key)).toBe(changes.at(-1));
  });

  it("releases the installed content when the guest crossing throws, so a failure can be retried", async () => {
    let attempts = 0;
    const publisher = createContributionsPublisher<Environment>({
      registryGeneration: (environment) => environment.generation,
      buildPack: () => fixture.pack,
      install: async () => {
        attempts += 1;
        if (attempts === 1) throw new Error("guest instance busy");
      },
    });
    expect((await publisher.publish(sessionKey(3), environment)).status).toBe("failed");
    expect(publisher.installedFor(sessionKey(3))).toBe(null);
    expect((await publisher.publish(sessionKey(3), environment)).status).toBe("installed");
    expect(attempts).toBe(2);
  });
});

describe("structured Workshop contribution crossing", () => {
  const label = { en: "Workshop", de: "Werkstatt" };
  const makeApp = (commands: readonly { readonly id: string; readonly args?: readonly { readonly id: string }[] }[]) =>
    ({ id: workshopWire.appId, label, commands }) as unknown as AppDefinition;
  const bulk = { id: workshopWire.command, args: [{ id: workshopWire.entryArgument, schema: workshopWire.entrySchema }] };
  const textCommand = { id: workshopWire.textCommand, args: [{ id: "json" }, { id: "page" }, { id: "pageCount" }] };

  it("uses the app-owned entries command and preserves exact receiver identity", () => {
    const app = makeApp([textCommand, bulk]);
    const command = appContributionCommandV1(app);
    expect(command?.id).toBe(workshopWire.command);
    expect(contributionCommandArgumentsV1(command!, "[]")).toEqual({ entries: [] });
    expect(appContributionCommandV1(makeApp([{ id: workshopWire.command }]))).toBeUndefined();
    expect(appContributionCommandV1(makeApp([]))).toBeUndefined();
  });

  it("routes each hosted slot to its exact app, view and live owner", () => {
    type Mounts = Parameters<typeof hostedContributionReceiversV1>[1];
    type Contributor = Mounts extends ReadonlyMap<string, infer Value> ? Value : never;
    type Programs = Parameters<typeof hostedContributionReceiversV1>[2];
    const owner = { pluginId: workshopWire.pluginId, instanceId: workshopWire.hosted.parentInstance };
    const first = makeApp([bulk]);
    const second = { ...first, id: first.id + ":guide", commands: makeApp([textCommand]).commands };
    const handle = { pluginId: workshopWire.pluginId };
    const firstView = { panels: [], activeWindowId: "workshop" };
    const secondView = { panels: [], activeWindowId: "guide" };
    const mount = (app: AppDefinition, instanceId: number, viewState: object, ownerId: string, program = handle) =>
      ({ ownerId, appId: app.id, instanceId, viewState, pluginId: owner.pluginId, handle: program }) as unknown as Contributor;
    const mounts = new Map(workshopWire.hosted.mounts.map(row => [
      row.slot, mount(row.app ? second : first, row.instance, row.app ? secondView : firstView,
        `${owner.pluginId}:${row.parent}:${row.slot}`, row.currentHandle ? handle : { ...handle }),
    ] as const));
    const programs = [{ handle, manifest: { apps: [first, second] } }] as unknown as Programs;
    const receivers = hostedContributionReceiversV1(owner, mounts, programs);
    expect(receivers.map(({ session }) => session.instanceId)).toEqual(workshopWire.hosted.expectedInstances);
    expect(receivers.map(({ session }) => session.app.id)).toEqual([first.id, second.id]);
    expect(receivers[0]?.session.viewState).toBe(firstView);
    expect(receivers[1]?.session.viewState).toBe(secondView);
    expect(receivers.every(({ lease }) => lease.isCurrent())).toBe(true);
    mounts.set("workshop", mount(first, 9, firstView, `${owner.pluginId}:7:workshop`));
    expect(receivers[0]?.lease.isCurrent()).toBe(false);
    expect(receivers[1]?.lease.isCurrent()).toBe(true);
  });

  it("requires the mounted receiver to declare an array of objects", () => {
    for (const schema of [{ kind: "string" }, { kind: "array", items: { kind: "string" } }]) {
      const wrongShape = { id: workshopWire.command, args: [{ id: workshopWire.entryArgument, schema }] };
      expect(appContributionCommandV1(makeApp([wrongShape]))).toBeUndefined();
      expect(appContributionCommandV1(makeApp([wrongShape, textCommand]))?.id).toBe(workshopWire.textCommand);
    }
  });

  it("puts the full Workshop catalog in one bounded Pack with independently releasable entries", () => {
    const app = makeApp([bulk]);
    const entries = [
      ...workshopWire.machines.map((bytes, i) => ({ pluginId: `machine-${i}`, topicContribution: { topic: "process.machines", payload: { appId: "process3d-play", moduleId: `material-${i}`, machinesJson: "x".repeat(bytes) } } })),
      ...Array.from({ length: workshopWire.toolCount }, (_, i) => ({ pluginId: `tool-${i}`, topicContribution: { topic: "process.machines", payload: { appId: "process3d-play", moduleId: `material-${i % 4}`, toolsJson: JSON.stringify([{ id: `tool-${i}`, label: "ü".repeat(workshopWire.toolBytes / 2) }]) } } })),
    ];
    const command = appContributionCommandV1(app)!;
    const args = contributionCommandArgumentsV1(command, JSON.stringify(entries));
    const invocation = JSON.parse(encodeAppCommandInvocation(workshopWire.pluginId, app, command.id, args));
    expect(invocation.address.owner).toEqual({ app: { pluginId: workshopWire.pluginId, appId: workshopWire.appId } });
    expect(invocation.arguments?.entries).toEqual(args.entries);
    const wire = encodePackValue(invocation);
    expect(wire.byteLength).toBeGreaterThan(2_000_000);
    expect(wire.byteLength).toBeLessThan(workshopWire.byteLimit);
    const decoded = decodePackValue(wire) as typeof invocation;
    expect(decoded.arguments.entries).toEqual(entries);
    expect(decoded.arguments).not.toHaveProperty("json");
    expect(Math.max(...entries.map((entry) => new TextEncoder().encode(JSON.stringify(entry)).byteLength))).toBeLessThan(workshopWire.backingLimit);
  });

  it("schedules the catalog command on background ingress", () => {
    const command = appContributionCommandV1(makeApp([bulk]))!;
    const invocation = {
      address: { owner: { app: { pluginId: workshopWire.pluginId, appId: workshopWire.appId } }, commandId: command.id },
      arguments: contributionCommandArgumentsV1(command, "[]"),
    };
    const encoded = encodeAppCommand({ Command: { seq: 1, command: Array.from(encodePackValue(invocation)), view_state: [] } });
    expect(inspectEncodedAppCommand([encoded])).toMatchObject({ actionId: workshopWire.command, lane: workshopWire.ingressLane });
  });

  it("uses Process text argument names from the mounted descriptor", () => {
    const command = appContributionCommandV1(makeApp([{ id: workshopWire.textCommand, args: [{ id: "json" }, { id: "unit" }, { id: "unitCount" }] }]))!;
    expect(contributionCommandArgumentsV1(command, "[]")).toEqual({ json: "[]" });
  });

  it("keeps the existing command contract for receivers that declare it", () => {
    const app = makeApp([textCommand]);
    const command = appContributionCommandV1(app)!;
    expect(command.id).toBe(workshopWire.textCommand);
    expect(contributionCommandArgumentsV1(command, "[]"))
      .toEqual({ json: "[]", page: 0, pageCount: 1 });
  });
});
