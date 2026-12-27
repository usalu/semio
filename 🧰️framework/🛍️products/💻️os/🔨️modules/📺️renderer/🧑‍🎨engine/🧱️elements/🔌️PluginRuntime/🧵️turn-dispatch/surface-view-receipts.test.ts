import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { reservePanelSurfaceViews, SurfaceViewReceipts } from "./surface-view-receipts.ts";
import { observeActorSurfaceViews, runPluginLifecycleTurn } from "./🟦️.ts";
import { uiRefreshSurfaceEvents } from "../🖼️surface-refresh/🟦️.ts";
import { retainedSurfaceId } from "../🪝️wire-codec/🟦️.ts";

test("retains only the current request from the captured actor lifetime", () => {
  const fixture = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🎯️surface-view/🔣️.json"), "utf8"));
  const bytes = Uint8Array.from(fixture.bytes);
  const owner = new SurfaceViewReceipts(() => ({ activationGeneration: 1n, instanceId: 7, guestLifetime: 2n }), 1);
  const events: string[] = [];
  const stop = owner.subscribe(event => events.push(`${event.kind}:${event.viewSequence}`));
  owner.expect("7:results", 3n, "window-a");
  owner.receive(bytes);
  expect(owner.current("7:results", 3n)).toBe(bytes);
  expect(() => owner.expectMany([{ surface: "7:results", sequence: 4n, focusedWindowId: "window-a" }, { surface: "7:other", sequence: 5n, focusedWindowId: "window-a" }])).toThrow();
  expect(owner.current("7:results", 3n)).toBe(bytes);
  expect(events).toEqual(["requested:3", "completed:3"]);
  const replay: string[] = [];
  const stopReplay = owner.subscribe(event => replay.push(`${event.kind}:${event.viewSequence}`));
  expect(replay).toEqual(["requested:3", "completed:3"]);
  stopReplay();
  owner.expect("7:results", 4n, "window-b");
  owner.receive(bytes);
  expect(owner.current("7:results", 4n)).toBeNull();
  expect(() => owner.expect("7:other", 5n, "window-b")).toThrow();
  expect(() => owner.expect("7:results", 4n, "window-b")).toThrow();
  expect(() => owner.expect("7:results", 5n, "window-b", Number.MAX_SAFE_INTEGER + 1)).toThrow();
  expect(() => owner.expect("7:results", 1n << 64n, "window-b")).toThrow();
  const wrongOwner = new SurfaceViewReceipts(() => ({ activationGeneration: 1n, instanceId: 7, guestLifetime: 3n }));
  wrongOwner.expect("7:results", 3n, "window-a");
  wrongOwner.receive(bytes);
  expect(wrongOwner.current("7:results", 3n)).toBeNull();
  stop();
  owner.clear();
  expect(owner.current("7:results", 4n)).toBeNull();
  expect(() => owner.expect("7:results", 5n, "window-a")).toThrow();
});

test("a sequenced visible batch reserves panels without consuming window slots", () => {
  const owner = new SurfaceViewReceipts(() => ({ activationGeneration: 1n, instanceId: 7, guestLifetime: 2n }), 1);
  const received: [string, bigint][] = [];
  owner.subscribe(event => received.push([event.surface, event.viewSequence]));
  const request = {
    viewState: { locale: "en", terminology: "reuse", windowInstances: [{ id: "model", windowKindId: "model" }] },
    windows: [{ key: "model", bodyKey: "model" }],
    panels: [{ key: "results", bodyKey: "results" }],
    tools: {},
  } satisfies Parameters<typeof uiRefreshSurfaceEvents>[1];
  const events = uiRefreshSurfaceEvents(7, request).map((event, index) => ({
    ...event,
    payload: { ...event.payload, viewSequence: BigInt(index + 1) },
  }));
  reservePanelSurfaceViews(owner, events, new Set(["7:results"]), event => retainedSurfaceId(7, (event.payload as { surface: { surface: string } }).surface.surface), "model", 8);
  expect(received).toEqual([["7:results", 2n]]);
});

test("lifecycle and patch acknowledgement turns deliver the original page before returning", async () => {
  const fixture = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🎯️surface-view/🔣️.json"), "utf8"));
  const bytes = Uint8Array.from(fixture.bytes);
  const received: Uint8Array[] = [];
  const stop = observeActorSurfaceViews("surface-observer-test", page => received.push(page));
  const owner = {
    activation: { actorId: "surface-observer-test" },
    poll: async () => ({ surfaceViewReceipt: bytes }),
    submitUiAcknowledgements: async () => ({ results: [{ surfaceViewReceipt: bytes }], receipts: [{}] }),
  };
  try {
    const poll = await runPluginLifecycleTurn(owner as never, { kind: "poll" }, {} as never);
    expect(received).toEqual([bytes]);
    expect(poll.turn.surfaceViewReceipt).toBe(bytes);
    await runPluginLifecycleTurn(owner as never, { kind: "issued-ui-acks", entries: [{} as never] }, {} as never);
    expect(received).toEqual([bytes, bytes]);
  } finally { stop(); }
});
