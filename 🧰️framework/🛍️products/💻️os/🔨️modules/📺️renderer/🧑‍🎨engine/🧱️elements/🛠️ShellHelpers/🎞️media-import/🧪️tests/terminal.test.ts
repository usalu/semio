import { describe, expect, it, vi } from "vitest";
import { awaitImportPickTerminalV1 } from "../🟦️.ts";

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
