import assert from "node:assert/strict";
import { applyPatch } from "fast-json-patch";
import { describe, expect, it } from "vitest";
import { inputActionWindowV1, inputActionWithWindowV1, windowOwnedDispatchV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { surfaceActionArgs } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import fixture from "../🧫️fixtures/🔬️window-action-context/🔣️.json";

/** 🎯️ RFC 6902 independently projects the host target onto the shared native action fixtures. */
export function testWindowActionContextOracle(): void {
  assert.notEqual(fixture.activeWindowId, fixture.clickedWindowId);
  for (const test of fixture.cases) {
    const result = applyPatch(structuredClone(test.args ?? {}), [{ op: "add", path: "/windowId", value: fixture.clickedWindowId }], true).newDocument;
    assert.deepEqual(result, test.expected);
  }
}

describe("window action context", () => {
  it("binds editor actions to the mounted surface and pane while retaining domain arguments", () => {
    for (const test of [...fixture.surfaceCases, ...fixture.windowlessSurfaceCases]) {
      const original = test.args === undefined ? undefined : Object.freeze(test.args);
      const windowId = "windowId" in test && typeof test.windowId === "string" ? test.windowId : undefined;
      const operations: { op: "add"; path: string; value: string }[] = [{ op: "add", path: "/surfaceId", value: test.surfaceId }];
      if (windowId !== undefined) operations.push({ op: "add", path: "/windowId", value: windowId });
      const expected = applyPatch(structuredClone(test.args ?? {}), operations, true).newDocument;
      expect(expected).toEqual(test.expected);
      expect(surfaceActionArgs(test.surfaceId, original, windowId)).toEqual(expected);
    }
  });

  it("projects the clicked window onto every shared fixture case (RFC 6902 oracle)", () => {
    expect(fixture.cases.length).toBeGreaterThan(0);
    testWindowActionContextOracle();
  });

  it("resolves a control action to its clicked window, never the focused one, without touching domain args", () => {
    for (const test of fixture.cases) {
      const bound = inputActionWithWindowV1({ controllerId: "c", action: "a", args: test.args ?? undefined }, fixture.clickedWindowId);
      expect(inputActionWindowV1(bound, fixture.activeWindowId), JSON.stringify(test.args)).toBe(fixture.clickedWindowId);
      expect(bound.args).toEqual(test.args ?? undefined);
    }
  });

  it("falls back to an explicit args.windowId, then to the focused window", () => {
    expect(inputActionWindowV1({ controllerId: "c", action: "a", args: { windowId: fixture.clickedWindowId } }, fixture.activeWindowId)).toBe(fixture.clickedWindowId);
    expect(inputActionWindowV1({ controllerId: "c", action: "a" }, fixture.activeWindowId)).toBe(fixture.activeWindowId);
    expect(inputActionWindowV1({ controllerId: "c", action: "a" }, null)).toBeNull();
  });

  it("attributes every window-owned emitter to its own window while another window has focus; bare dispatch keeps focus", () => {
    expect(fixture.emitters.length).toBeGreaterThan(0);
    const seen: Array<{ readonly windowId: string | null; readonly origin: unknown }> = [];
    const send = (action: Parameters<typeof inputActionWindowV1>[0], lifecycle?: string) => {
      seen.push({ windowId: inputActionWindowV1(action, fixture.activeWindowId), origin: lifecycle ?? action.provenance?.origin });
    };
    const owned = windowOwnedDispatchV1(send, fixture.clickedWindowId);
    for (const test of fixture.emitters) {
      owned({ controllerId: "c", action: test.action, args: test.args ?? undefined });
      send({ controllerId: "c", action: test.action, args: test.args && "windowId" in test.args ? undefined : (test.args ?? undefined) });
    }
    expect(seen.filter((_, i) => i % 2 === 0).every((entry) => entry.windowId === fixture.clickedWindowId)).toBe(true);
    expect(seen.filter((_, i) => i % 2 === 1).every((entry) => entry.windowId === fixture.activeWindowId)).toBe(true);
  });

  it("attributes a window-less emitter (the docked command panel) to the focused window, so a journey must focus the window it means", () => {
    expect(fixture.windowless.length).toBeGreaterThan(0);
    for (const test of fixture.windowless) {
      const action = { controllerId: "c", action: test.action, args: test.args };
      expect(inputActionWindowV1(action, fixture.activeWindowId), test.emitter).toBe(fixture.activeWindowId);
      expect(inputActionWindowV1(inputActionWithWindowV1(action, fixture.clickedWindowId), fixture.activeWindowId), test.emitter).toBe(fixture.clickedWindowId);
    }
  });
});
