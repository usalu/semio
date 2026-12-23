/** 🧪️ Frame codec: 14 tests covering bridge frame codec (imported, not reimplemented) round-trips through every P1b fixture; has fixture rows in both directions; ${row.direction} ${row.variant} encodes to the fixture hex and decodes… */
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/AgentBridge/🧬️frame-codec.test.ts
/** 🧬️ AgentBridge frame laws: the imported codec fixtures, the inbound ShellCommand application, the Shell state frame, the inference-state parity and the protected connection ownership. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { type AgentBridgeConfig, useAgentBridge, bridgeProtocols, createDefaultShellState } from "../../🟦️.tsx";
import { applyInboundShellCommand, buildShellStateFrame, createReducerShellPortV1, createShellStateStampV1, decodeJsonPayload, encodeJsonPayload, followAgentShellPortV1 } from "../../🟢️shared/🟦️.tsx";
import { bytesToHex, decodeShellToGateway, decodeGatewayToShell, encodeShellToGateway, encodeGatewayToShell, type GatewayToShell, type ShellToGateway } from "@semio-tech/framework/mcp/bridge";
import { documentInferencePortFixtureUrl } from "@semio-tech/framework-os-shell/testing/fixtures";
// #endregion 🔌️Adapters

const here = dirname(fileURLToPath(import.meta.url));

//#region 🔖️CodecParity
type FixtureRow = { readonly direction: "shell_to_gateway" | "gateway_to_shell"; readonly variant: string; readonly frame: unknown; readonly hex: string };

function loadFixtures(): readonly FixtureRow[] {
  const path = join(here, "..", "..", "..", "..", "..", "..", "🌉️mcp", "🧵️bridge", "🧪️tests/🧫️fixtures", "📨️frames.json");
  return JSON.parse(readFileSync(path, "utf8")) as FixtureRow[];
}

describe("bridge frame codec (imported, not reimplemented) round-trips through every P1b fixture", () => {
  const fixtures = loadFixtures();

  it("has fixture rows in both directions", () => {
    expect(fixtures.length).toBeGreaterThan(0);
    expect(fixtures.some((row) => row.direction === "shell_to_gateway")).toBe(true);
    expect(fixtures.some((row) => row.direction === "gateway_to_shell")).toBe(true);
  });

  for (const row of loadFixtures()) {
    it(`${row.direction} ${row.variant} encodes to the fixture hex and decodes back to the fixture frame`, () => {
      if (row.direction === "shell_to_gateway") {
        const frame = row.frame as ShellToGateway;
        const bytes = encodeShellToGateway(frame);
        expect(bytesToHex(bytes)).toBe(row.hex);
        expect(decodeShellToGateway(bytes)).toEqual(normalizeBigints(frame));
      } else {
        const frame = row.frame as GatewayToShell;
        const bytes = encodeGatewayToShell(frame);
        expect(bytesToHex(bytes)).toBe(row.hex);
        expect(decodeGatewayToShell(bytes)).toEqual(normalizeBigints(frame));
      }
    });
  }
});

/** 🔢️ Fixture JSON stores `u64` fields as plain numbers and `bytes` fields as plain number
 * arrays; the codec's decoded frames carry them as `bigint` and `Uint8Array` respectively.
 * Mirrors what a real caller does with fixture data — compare against the same shape `decode*`
 * actually returns. */
function normalizeBigints<T>(value: T): T {
  if (typeof value !== "object" || value === null) return value;
  if (Array.isArray(value)) return (value as unknown[]).map((entry) => normalizeBigints(entry)) as T;
  const clone: Record<string, unknown> = { ...(value as Record<string, unknown>) };
  for (const key of ["revision", "baseRevision", "inReplyTo", "seq"]) {
    if (key in clone && typeof clone[key] === "number") clone[key] = BigInt(clone[key] as number);
  }
  for (const key of ["state", "patch", "command"]) {
    if (key in clone && Array.isArray(clone[key])) clone[key] = new Uint8Array(clone[key] as number[]);
  }
  if ("frames" in clone && Array.isArray(clone.frames)) clone.frames = (clone.frames as number[][]).map((frame) => new Uint8Array(frame));
  return clone as T;
}
//#endregion 🔖️CodecParity

//#region 🔖️ApplyInboundShellCommand
describe("applyInboundShellCommand", () => {
  it("runs a valid ShellCommand on the port and emits an ok shellCommandResult frame", async () => {
    const port = createReducerShellPortV1();
    const { command, resultFrame } = await applyInboundShellCommand(port, 42n, encodeJsonPayload({ type: "setSearchOpen", open: true }));

    expect(command).toEqual({ type: "setSearchOpen", open: true });
    expect(port.observe()).toMatchObject({ searchOpen: true, revision: 1 });
    expect(resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 42n, ok: true, fault: null });
  });

  it("emits an ok:false frame carrying the port's fault and leaves the state untouched", async () => {
    const port = createReducerShellPortV1();
    const { resultFrame } = await applyInboundShellCommand(port, 7n, encodeJsonPayload({ type: "selectConflict", conflictId: "missing" }));

    expect(port.observe()).toEqual(createDefaultShellState());
    expect(resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 7n, ok: false, fault: "unknownConflict" });
  });

  it("rejects a malformed payload without throwing, and never invents a command", async () => {
    const { command, resultFrame } = await applyInboundShellCommand(createReducerShellPortV1(), 1n, new TextEncoder().encode("not json"));

    expect(command).toBeNull();
    expect(resultFrame.ok).toBe(false);
    expect(resultFrame.fault).toBeTruthy();
  });

  it("stamps a new revision exactly when the observed content changes", () => {
    const stamp = createShellStateStampV1();
    const state = createDefaultShellState();
    expect(stamp(state)).toMatchObject({ changed: true, state: { revision: 1 } });
    expect(stamp({ ...state, revision: 9 })).toMatchObject({ changed: false, state: { revision: 1 } });
    expect(stamp({ ...state, searchOpen: true })).toMatchObject({ changed: true, state: { revision: 2 } });
  });
});

describe("buildShellStateFrame", () => {
  it("round-trips a ShellState through JSON bytes", () => {
    const state = { ...createDefaultShellState(), searchOpen: true, revision: 3 };
    const frame = buildShellStateFrame(state);
    expect(frame.variant).toBe("shellState");
    if (frame.variant !== "shellState") throw new Error("unreachable");
    expect(frame.revision).toBe(3n);
    expect(decodeJsonPayload(frame.state)).toEqual(state);
  });

  it("hands the port the gateway's human approval only when the frame carries it", async () => {
    const seen: (boolean | undefined)[] = [];
    const port = { observe: () => null, execute: (_command: unknown, _notice: unknown, approved?: boolean) => (seen.push(approved), null) };
    await applyInboundShellCommand(port, 9n, encodeJsonPayload({ type: "focusWindow", windowId: "w1" }));
    await applyInboundShellCommand(port, 10n, encodeJsonPayload({ type: "focusWindow", windowId: "w1" }), () => {}, true);
    expect(seen).toEqual([false, true]);
  });

  it("keeps the approval on a port that follows the mounted chrome", async () => {
    const seen: (boolean | undefined)[] = [];
    const slot = { current: createReducerShellPortV1() };
    const port = followAgentShellPortV1(slot);
    slot.current = { observe: () => null, execute: (_command, _notice, approved) => (seen.push(approved), null) };
    await applyInboundShellCommand(port, 11n, encodeJsonPayload({ type: "focusWindow", windowId: "w1" }), () => {}, true);
    expect(seen).toEqual([true]);
  });

  it("answers a command whose outcome arrives later with that outcome", async () => {
    const port = { observe: () => null, execute: () => Promise.resolve("approval.required: held") };
    expect((await applyInboundShellCommand(port, 12n, encodeJsonPayload({ type: "setActiveExample", exampleId: "a" }))).resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 12n, ok: false, fault: "approval.required: held" });
  });
});
//#endregion 🔖️ApplyInboundShellCommand

describe("AgentBridge inference state parity", () => {
  it("starts from the neutral Shell state and applies the exact inference port command", async () => {
    const { default: equal } = await import("fast-deep-equal");
    const fixture = JSON.parse(readFileSync(documentInferencePortFixtureUrl, "utf8"));
    const state = createDefaultShellState();
    expect(equal(state, fixture.state)).toBe(true);
    expect(state).toEqual(fixture.state);
    const port = createReducerShellPortV1(state);
    expect((await applyInboundShellCommand(port, 8n, encodeJsonPayload(fixture.command))).resultFrame.ok).toBe(true);
    expect(equal(port.observe(), fixture.expected.state)).toBe(true);
    expect(port.observe()).toEqual(fixture.expected.state);
    expect(state.inferencePortByDocument).toEqual({});
  });

  it("spells the neutral state exactly once, in the shell SSOT twin", async () => {
    const { defaultShellState } = await import("@semio-tech/framework/shell");
    expect(createDefaultShellState).toBe(defaultShellState);
    expect(Object.keys(createDefaultShellState()).sort()).toEqual(Object.keys(defaultShellState()).sort());
  });
});

describe("AgentBridge protected connection ownership", () => {
  it("retires the old socket before a replacement or disabled configuration", async () => {
    const { renderHook } = await import("@testing-library/react");
    const opened: { url: string; protocols: readonly string[]; closed: boolean }[] = [];
    class Socket {
      static OPEN = 1;
      readonly readyState = 1;
      readonly record: (typeof opened)[number];
      constructor(url: string, protocols: readonly string[]) {
        this.record = { url, protocols, closed: false };
        opened.push(this.record);
      }
      send(_bytes: Uint8Array): void {}
      close(): void { this.record.closed = true; }
    }
    vi.stubGlobal("WebSocket", Socket);
    const first = { url: "ws://127.0.0.1:6300/bridge", admissionProof: "session.v1.first.proof" };
    const second = { url: "ws://127.0.0.1:6301/bridge", admissionProof: "session.v1.second.proof" };
    const initialProps: { config: AgentBridgeConfig | null } = { config: first };
    const hook = renderHook(({ config }) => useAgentBridge({ config }), { initialProps });
    try {
      expect(opened).toEqual([{ url: first.url, protocols: bridgeProtocols(first), closed: false }]);
      hook.rerender({ config: second });
      expect(opened).toEqual([
        { url: first.url, protocols: bridgeProtocols(first), closed: true },
        { url: second.url, protocols: bridgeProtocols(second), closed: false },
      ]);
      hook.rerender({ config: null });
      expect(opened.every((socket) => socket.closed)).toBe(true);
      expect(hook.result.current.status).toBe("disabled");
    } finally {
      hook.unmount();
      vi.unstubAllGlobals();
    }
  });
});
