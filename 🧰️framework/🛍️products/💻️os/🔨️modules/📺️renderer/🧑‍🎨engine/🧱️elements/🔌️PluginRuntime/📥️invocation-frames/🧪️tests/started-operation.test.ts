import { describe, expect, it, vi } from "vitest";
import { encodeAppFrame, decodeAppFrame } from "@semio-tech/framework/app-channel";
import { encodePackValue } from "@semio-tech/framework/packs";
import { shellFrameBytes } from "../../🪝️wire-codec/🟦️.ts";
import { createStartedOperationObserverV1 } from "../started-operation.ts";
import fixture from "./started-operation.json";

const frame = (output: unknown, seq = fixture.sequence, instance = fixture.instance) => ({
  tag: "send-message",
  val: { target: { tag: "shell", val: instance }, payload: Array.from(encodeAppFrame({ Invocation: { in_reply_to: seq, output: Array.from(encodePackValue(output)), diagnostics: [], ui_scope: [], history_patch: [], messages: [], mutations: [], inverse_group: [] } })) },
});

describe("started operation observation", () => {
  it("reports only the current addressed sequence once, retaining the original frame", () => {
    const notify = vi.fn();
    const observe = createStartedOperationObserverV1(fixture.instance, fixture.sequence, notify, () => true);
    const valid = frame({ operationId: fixture.operationId, generation: fixture.generation });
    observe([frame({ operationId: "2", generation: "1" }, fixture.sequence + 1), frame({ operationId: "3", generation: "1" }, fixture.sequence, fixture.instance + 1)]);
    for (const invalid of fixture.invalid) observe([frame(invalid)]);
    expect(notify).not.toHaveBeenCalled();
    observe([valid, valid]);
    observe([valid]);
    expect(notify).toHaveBeenCalledTimes(1);
    expect(notify).toHaveBeenCalledWith({ operationId: fixture.operationId, generation: fixture.generation });
    expect(decodeAppFrame(shellFrameBytes(valid, fixture.instance)!)).toHaveProperty("Invocation.in_reply_to", fixture.sequence);
  });

  it("ignores retired and unaddressed calls and isolates callback failures", () => {
    const notify = vi.fn(() => { throw new Error("observer failure"); });
    const valid = frame({ operationId: fixture.operationId, generation: fixture.generation });
    createStartedOperationObserverV1(fixture.instance, fixture.sequence, notify, () => false)([valid]);
    createStartedOperationObserverV1(fixture.instance, null, notify, () => true)([valid]);
    expect(notify).not.toHaveBeenCalled();
    const observe = createStartedOperationObserverV1(fixture.instance, fixture.sequence, notify, () => true);
    expect(() => observe([valid])).not.toThrow();
    observe([valid]);
    expect(notify).toHaveBeenCalledTimes(1);
  });
});
