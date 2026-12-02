/** 🎯️ A committed utility request applies once per revision, never on first sight. */
import { describe, expect, it } from "vitest";
import type { WindowEngagement } from "@semio-tech/framework";
import { applyRequestedUtilitiesV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🟦️.ts";

const engagement = (revision?: number): WindowEngagement => (revision === undefined ? {} : { requestedUtility: { utility: "select", revision } });

describe("requested utility", () => {
  it("records the first sight, applies a newer revision once and ignores a repeat", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

  it("applies the first request of a window that was first seen without one", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement() }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(1) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

  it("resets revisions when a different session reuses a window id", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(8) }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement() }, write, true);
    applyRequestedUtilitiesV1(ledger, { w: engagement(1) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

});
