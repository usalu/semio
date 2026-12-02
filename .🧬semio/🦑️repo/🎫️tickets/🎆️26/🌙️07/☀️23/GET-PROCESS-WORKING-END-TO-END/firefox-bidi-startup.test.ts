/** 🧪️ Tests bounded Firefox BiDi startup without launching a browser. */
import { describe, expect, it } from "bun:test";
import { connectFirefoxBiDi } from "./firefox-bidi-startup";

type Fake = { onopen: (() => void) | null; onerror: (() => void) | null; onclose: (() => void) | null; closed: boolean; close(): void };
const fake = (): Fake => ({ onopen: null, onerror: null, onclose: null, closed: false, close() { this.closed = true; } });

describe("Firefox BiDi startup", () => {
  it("retries refused or stalled sockets and returns the later open connection", async () => {
    const sockets: Fake[] = [];
    const socket = await connectFirefoxBiDi("ws://test", { timeoutMs: 2000, attemptTimeoutMs: 20, retryMs: 1, alive: () => true, socket: () => {
      const current = fake(); sockets.push(current);
      if (sockets.length === 1) setTimeout(() => current.onerror?.(), 0);
      if (sockets.length === 3) setTimeout(() => current.onopen?.(), 0);
      return current as unknown as WebSocket;
    } });
    expect(sockets.length).toBe(3);
    expect(sockets.slice(0, 2).every((item) => item.closed)).toBe(true);
    expect(socket).toBe(sockets[2] as unknown as WebSocket);
    expect(sockets[2]!.closed).toBe(false);
  });

  it("bounds a hanging connection and closes it", async () => {
    const sockets: Fake[] = [];
    await expect(connectFirefoxBiDi("ws://test", { timeoutMs: 30, attemptTimeoutMs: 10, retryMs: 1, alive: () => true, socket: () => { const current = fake(); sockets.push(current); return current as unknown as WebSocket; } })).rejects.toThrow("firefox bidi unreachable");
    expect(sockets.length).toBeGreaterThan(0);
    expect(sockets.every((item) => item.closed)).toBe(true);
  });

  it("stops retrying when Firefox is no longer alive", async () => {
    let active = true;
    const sockets: Fake[] = [];
    await expect(connectFirefoxBiDi("ws://test", { timeoutMs: 1000, attemptTimeoutMs: 20, retryMs: 1, alive: () => active, socket: () => {
      const current = fake(); sockets.push(current); setTimeout(() => { active = false; current.onerror?.(); }, 0); return current as unknown as WebSocket;
    } })).rejects.toThrow("firefox exited before bidi became reachable");
    expect(sockets.length).toBe(1);
    expect(sockets[0]!.closed).toBe(true);
  });
});
