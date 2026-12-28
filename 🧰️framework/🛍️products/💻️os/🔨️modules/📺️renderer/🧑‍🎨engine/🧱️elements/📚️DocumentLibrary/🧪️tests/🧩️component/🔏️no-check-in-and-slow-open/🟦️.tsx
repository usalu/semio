// @vitest-environment node
import { afterEach, describe, expect, it, vi } from "vitest";
import { ARCHIVE_STALL_PATIENCE_MS_V1, archiveStallWatchV1 } from "../../../../../../../../../../🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { checkInHeldBackV1, drawingFailedToLoadV1 } from "../../../🧭️session/🟦️.ts";

afterEach(() => vi.useRealTimers());

const commit = (message?: string) => ({ controllerId: "draw", action: "commitCheckpoint", args: message === undefined ? undefined : { message } });

describe("check-ins of a drawing kept in this browser", () => {
  it("drops the shell's own, answers a person's in words, and leaves other shells alone", () => {
    expect(checkInHeldBackV1(commit("auto"), true)).toBe("drop");
    expect([checkInHeldBackV1(commit(), true), checkInHeldBackV1(commit("v1"), true), checkInHeldBackV1({ controllerId: "framework.checkin", action: "submit" }, true)]).toEqual(["say", "say", "say"]);
    expect([checkInHeldBackV1(commit("auto"), false), checkInHeldBackV1({ controllerId: "draw", action: "undo" }, true)]).toEqual(["pass", "pass"]);
  });
});

const after = <T,>(milliseconds: number, value: T) => new Promise<T>((resolve) => setTimeout(() => resolve(value), milliseconds));
const status = { completed: 0, total: 0 };

describe("a program that takes long to open a drawing", () => {
  it("is waited for while its answer is out, and the drawing opens", async () => {
    vi.useFakeTimers();
    const watch = archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1);
    const reply = watch.bound(after(40_000, "ready"));
    await vi.advanceTimersByTimeAsync(40_000);
    expect(await reply).toBe("ready");
    expect(() => watch.observe(status)).not.toThrow();
  });
  it("is given up after two minutes without any answer", async () => {
    vi.useFakeTimers();
    const refused = expect(archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1).bound(new Promise(() => {}))).rejects.toThrow("no progress");
    await vi.advanceTimersByTimeAsync(120_000);
    await refused;
  });
  it("is given up after fifteen seconds of quick answers without progress", async () => {
    vi.useFakeTimers();
    const watch = archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1);
    let answered = 0;
    const polling = (async () => {
      for (;;) {
        await watch.bound(after(100, null));
        watch.observe(status);
        answered++;
      }
    })();
    const refused = expect(polling).rejects.toThrow("no progress");
    await vi.advanceTimersByTimeAsync(ARCHIVE_STALL_PATIENCE_MS_V1 + 200);
    await refused;
    expect(answered).toBeGreaterThan(100);
  });
});

describe("a stored drawing that does not load", () => {
  it("leads to the ways out when it stalls or the program gives up, not for other failures", () => {
    const named = (name: string) => Object.assign(new Error("x"), { name });
    expect(["DocumentArchiveStalledError", "DocumentArchiveFaultError", "QuotaExceededError"].map((name) => drawingFailedToLoadV1(named(name)))).toEqual([true, true, false]);
  });
});
