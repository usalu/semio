import { describe, expect, test } from "bun:test";
import { decodePackValue } from "@semio-tech/framework/packs";
import { invokeNaturalFileActionV1 } from "../🟦️.ts";

function fixture() {
  const calls: unknown[] = [];
  const session = { pluginId: "p", instanceId: 7, app: { id: "a" } };
  const plugin = {
    pluginId: "p",
    commitHold: async (...args: unknown[]) => { calls.push(["hold", ...args]); return () => calls.push(["release"]); },
    sendNaturalSourceAction: async (...args: unknown[]) => { calls.push(["send", ...args]); },
  };
  const effectOwner = { session, plugin };
  const core = {
    isCurrentEffectOwner: () => true,
    directBrowserActorForSession: () => null,
    loadedPlugins: [{ handle: plugin }],
    openDocumentSessionsRef: { current: new Map([["d", { plugin, session, persistence: { published: async () => calls.push(["persist"]) } }]]) },
  };
  const app = { id: "a", actions: [{ id: "capture", args: [{ id: "fileAccept", default: ".epw" }, { id: "fileMediaType", default: "text/plain" }, { id: "fileMaximumBytes", default: 100 }] }], windowKinds: [] };
  const task = { signal: new AbortController().signal, progress: () => {} };
  const request = { core, effectOwner, app, file: new File(["weather"], "weather.epw"), actionId: "capture", args: { value: "x", hash: "h", size: 7 }, task } as any;
  return { calls, core, plugin, request };
}

describe("owned exact natural-file invocation", () => {
  test("sends the declared action, exact args, and persists before release", async () => {
    const { request, calls } = fixture();
    await invokeNaturalFileActionV1(request);
    expect(calls.map((entry: any) => entry[0])).toEqual(["hold", "send", "persist", "release"]);
    const sent = calls[1] as any[];
    expect(sent[1]).toBe(7);
    expect(sent[2]).toEqual({ formatKind: "capture", extension: ".epw", mediaType: "text/plain", binary: true });
    expect(sent[3].id).toBe("capture");
    expect(decodePackValue(sent[3].args)).toEqual(request.args);
    expect(sent[4]).toBe(request.file);
    expect(sent[5].signal).toBe(request.task.signal);
  });
  test("propagates refusal and releases the hold without publishing", async () => {
    const { request, calls, plugin } = fixture();
    const refusal = new Error("refused");
    plugin.sendNaturalSourceAction = async () => { throw refusal; };
    await expect(invokeNaturalFileActionV1(request)).rejects.toBe(refusal);
    expect(calls.map((entry: any) => entry[0])).toEqual(["hold", "release"]);
  });
  test("rejects undeclared actions, stale owners and pre-cancelled work", async () => {
    for (const change of [(f: any) => f.request.actionId = "other", (f: any) => f.core.isCurrentEffectOwner = () => false, (f: any) => { const c = new AbortController(); c.abort(); f.request.task.signal = c.signal; }]) {
      const f = fixture(); change(f);
      await expect(invokeNaturalFileActionV1(f.request)).rejects.toBeDefined();
      expect(f.calls).toEqual([]);
    }
  });
  test("rechecks cancellation and ownership after waiting for the hold", async () => {
    for (const cancelled of [false, true]) {
      const f = fixture();
      const controller = new AbortController();
      f.request.task.signal = controller.signal;
      f.plugin.commitHold = async () => {
        f.calls.push(["hold"]);
        if (cancelled) controller.abort(); else f.core.isCurrentEffectOwner = () => false;
        return () => f.calls.push(["release"]);
      };
      await expect(invokeNaturalFileActionV1(f.request)).rejects.toBeDefined();
      expect(f.calls).toEqual([["hold"], ["release"]]);
    }
  });
  test("refuses a local route without its commit hold", async () => {
    const f = fixture();
    (f.plugin as any).commitHold = undefined;
    await expect(invokeNaturalFileActionV1(f.request)).rejects.toThrow("action-child-unavailable");
    expect(f.calls).toEqual([]);
  });

});
