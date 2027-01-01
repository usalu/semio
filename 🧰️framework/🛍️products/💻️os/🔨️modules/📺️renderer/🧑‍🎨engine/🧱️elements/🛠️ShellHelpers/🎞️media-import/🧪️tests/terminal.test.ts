import { describe, expect, it, vi } from "vitest";
import { awaitImportPickTerminalV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

describe("required import terminal observation", () => {
  for (const stage of ["absent", "registration-fault"] as const) it(`refuses an unavailable terminal subscription (${stage})`, async () => {
    vi.useFakeTimers();
    let current = true;
    const cancel = vi.fn(), warn = vi.fn(), failure = vi.fn();
    const watch = stage === "absent" ? undefined : () => { throw new Error("observer-unavailable"); };
    const pending = awaitImportPickTerminalV1(watch, () => current, cancel, undefined, warn);
    void pending.catch(failure);
    try {
      await vi.advanceTimersByTimeAsync(0);
      expect(failure).toHaveBeenCalledExactlyOnceWith(new Error("import-pick.completion-unconfirmed"));
      expect(warn).toHaveBeenCalledOnce();
      expect(cancel).toHaveBeenCalledTimes(stage === "registration-fault" ? 1 : 0);
    } finally {
      current = false;
      await vi.advanceTimersByTimeAsync(250);
      await pending.catch(() => {});
      vi.useRealTimers();
    }
  });

  it.each(fixture.terminalRetirement)("$name", async (law) => {
    let current = law.retired === "before-receipt";
    let terminal: ((completion: { fault?: unknown }) => void) | undefined;
    const dispose = vi.fn(), cancel = vi.fn(), warn = vi.fn();
    const watch = vi.fn((receive: typeof terminal) => { terminal = receive; return dispose; });
    const pending = awaitImportPickTerminalV1(watch, () => current, cancel, undefined, warn);
    const rejected = expect(pending).rejects.toThrow(law.error);
    if (terminal !== undefined) {
      current = false;
      terminal({ fault: law.fault });
    }
    await rejected;
    expect(watch).toHaveBeenCalledTimes(law.watches);
    expect(dispose).toHaveBeenCalledTimes(law.disposals);
    expect(cancel).not.toHaveBeenCalled();
    expect(warn).not.toHaveBeenCalled();
  });

  it("registers the terminal before forwarding cancellation for an already-aborted picker", async () => {
    const controller = new AbortController();
    controller.abort();
    const events: string[] = [];
    let terminal: ((completion: { fault?: unknown }) => void) | undefined;
    const pending = awaitImportPickTerminalV1(receive => {
      events.push("observe");
      terminal = receive;
      return () => { events.push("dispose"); };
    }, () => true, () => {
      events.push("cancel");
      terminal?.({});
    }, controller.signal);
    await Promise.resolve();
    terminal?.({});
    await pending;
    expect(events).toEqual(fixture.terminalCancellation.events);
  });

  it.each(fixture.terminalCancellation.sendFaults)("keeps observing after a %s cancel dispatch failure and reports it once", async (mode) => {
    vi.useFakeTimers();
    const warn = vi.fn(), dispose = vi.fn();
    let terminal!: (completion: { fault?: unknown }) => void;
    const controller = new AbortController();
    controller.abort();
    const pending = awaitImportPickTerminalV1(receive => { terminal = receive; return dispose; }, () => true,
      () => {
        const error = new Error("transport closed during cancel");
        if (mode === "async") return Promise.reject(error);
        throw error;
      }, controller.signal, warn);
    void pending.catch(() => {});
    try {
      await vi.advanceTimersByTimeAsync(0);
      expect(warn).toHaveBeenCalledTimes(fixture.terminalCancellation.sendFaultAdvisories);
      await vi.advanceTimersByTimeAsync(30_000);
      expect(warn).toHaveBeenCalledTimes(fixture.terminalCancellation.sendFaultAdvisories);
      terminal({});
      await pending;
      expect(dispose).toHaveBeenCalledOnce();
    } finally { vi.useRealTimers(); }
  });


  it("keeps a registered terminal until it arrives after the advisory and cancellation", async () => {
    vi.useFakeTimers();
    const cancel = vi.fn(), warn = vi.fn(), settled = vi.fn(), dispose = vi.fn();
    const controller = new AbortController();
    let terminal!: (completion: { fault?: unknown }) => void;
    try {
      const pending = awaitImportPickTerminalV1(receive => { terminal = receive; return dispose; }, () => true, cancel, controller.signal, warn);
      void pending.then(settled);
      controller.abort();
      await vi.advanceTimersByTimeAsync(30_000);
      expect(cancel).toHaveBeenCalledOnce();
      expect(warn).toHaveBeenCalledOnce();
      expect(settled).not.toHaveBeenCalled();
      terminal({});
      await pending;
      expect(settled).toHaveBeenCalledOnce();
      expect(dispose).toHaveBeenCalledOnce();
    } finally {
      vi.useRealTimers();
    }
  });
});
