import { afterEach, expect, test, vi } from "vitest";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { createRetainedUiIntake } from "../🟦️.ts";
import { submitPluginLifecycleTurn } from "../../🧵️turn-dispatch/🟦️.ts";
vi.mock("../../🧵️turn-dispatch/🟦️.ts", async (original) => ({ ...await original<typeof import("../../🧵️turn-dispatch/🟦️.ts")>(), submitPluginLifecycleTurn: vi.fn() }));
import { markInstanceLifecycleTurnV1 } from "../🔍️retirement-trace/🟦️.ts";

afterEach(() => vi.unstubAllGlobals());

test.each(fixture.cases)("lifecycle mark: $name", ({ general, retirement, marked }) => {
  const mark = vi.fn(), clearMarks = vi.fn();
  vi.stubGlobal("localStorage", { getItem: (key: string) => key === "SEMIO_RUNTIME_DIAGNOSTICS" ? general : retirement });
  vi.stubGlobal("performance", { getEntriesByName: () => [], clearMarks, mark });
  markInstanceLifecycleTurnV1(fixture.detail.pluginId, fixture.detail.instanceId, fixture.detail.step, "accepted-ack");
  expect(mark).toHaveBeenCalledTimes(marked ? 1 : 0);
  if (marked) {
    const [name, options] = mark.mock.calls[0]!;
    expect(name).toBe("semio.instance.lifecycle.turn");
    expect(options.detail).toEqual(fixture.detail);
    const validate = new Ajv().compile({ type: "object", required: ["pluginId", "instanceId", "step", "phase"], additionalProperties: false, properties: { pluginId: { type: "string" }, instanceId: { type: "integer" }, step: { type: "integer" }, phase: { const: "accepted-ack" } } });
    expect(validate(options.detail)).toBe(true);
  }
  expect(clearMarks).not.toHaveBeenCalled();
});

test("bounds marks and ignores an unavailable diagnostic port", () => {
  const mark = vi.fn(), clearMarks = vi.fn();
  vi.stubGlobal("localStorage", { getItem: () => "1" });
  vi.stubGlobal("performance", { getEntriesByName: () => Array(fixture.limit).fill({}), clearMarks, mark });
  markInstanceLifecycleTurnV1("process", 7, 3, "poll");
  expect(clearMarks).toHaveBeenCalledWith("semio.instance.lifecycle.turn");
  expect(mark.mock.invocationCallOrder[0]).toBeGreaterThan(clearMarks.mock.invocationCallOrder[0]!);
  vi.stubGlobal("localStorage", { getItem: () => { throw new Error("unavailable"); } });
  expect(() => markInstanceLifecycleTurnV1("process", 7, 4, "close")).not.toThrow();
});

test("the real close owner marks the accepted acknowledgement before propagating its failure", async () => {
  const mark = vi.fn(), failure = new Error("wasm trap");
  vi.stubGlobal("localStorage", { getItem: () => "1" });
  vi.stubGlobal("performance", { now: () => 0, getEntriesByName: () => [], clearMarks: vi.fn(), mark });
  vi.mocked(submitPluginLifecycleTurn).mockRejectedValueOnce(failure);
  let closing = false;
  const lease = { get pendingReceipt() { return closing ? { kind: "accepted" } : undefined; }, beginClose() { closing = true; }, progress() { return { kind: "closing" }; } };
  const scope = { pluginId: "process", uiRetirementByInstance: new Map(), uiSurfaceByInstance: new Map(), uiIntakesByInstance: new Map(), uiReadsByInstance: new Map() };
  const owner = createRetainedUiIntake(scope as never, {} as never);
  await expect(owner.retireInstanceLifecycle(7, lease as never, {} as never)).rejects.toBe(failure);
  expect(mark.mock.calls.map(([, options]) => options.detail.phase)).toEqual(["begin-close", "accepted-ack"]);
  expect(mark.mock.calls[1]![1].detail).toEqual({ pluginId: "process", instanceId: 7, step: 1, phase: "accepted-ack" });
});
