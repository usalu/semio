import { describe, expect, it } from "bun:test";
import { choiceAfterOpeningV1, coveredLoadV1, createDocumentSwitchesV1, loadInterruptionTextV1 } from "../../🟦️.ts";

describe("a load of the shown document", () => {
  it("is covered until it ends, failed or not", async () => {
    const switches = createDocumentSwitchesV1();
    expect(await coveredLoadV1(switches, async () => switches.current() !== null)).toBe(true);
    await expect(coveredLoadV1(switches, async () => { throw new Error("refused"); })).rejects.toThrow("refused");
    expect(switches.current()).toBeNull();
  });
  it("is aborted by the cover's cancel and leaves a running switch alone", async () => {
    const switches = createDocumentSwitchesV1();
    expect(await coveredLoadV1(switches, async (signal) => { switches.current()!.cancel(); return signal.aborted; })).toBe(true);
    const running = switches.begin("other");
    await coveredLoadV1(switches, async () => {});
    expect([switches.current(), running.signal.aborted]).toEqual([running, false]);
  });
});

describe("a choice made while the shown document opens", () => {
  it("runs once the read-back and its load have ended, without cancelling them", async () => {
    const switches = createDocumentSwitchesV1();
    let unread = true, release!: () => void, loading!: AbortSignal;
    const load = coveredLoadV1(switches, (signal) => { loading = signal; return new Promise<void>((resolve) => { release = resolve; }); });
    let turns = 0;
    const free = await choiceAfterOpeningV1(switches, () => unread, 1_000, async () => { turns += 1; if (turns === 2) { release(); await load; } if (turns === 4) unread = false; });
    expect([free, turns, loading.aborted]).toEqual([true, 4, false]);
  });
  it("is given up, and said, when the opening does not end", async () => {
    expect(await choiceAfterOpeningV1(createDocumentSwitchesV1(), () => true, 100, async () => {})).toBe(false);
  });
});

describe("a change a load ended or refused", () => {
  it("is said to the person, in their language, and nothing else is", () => {
    expect(loadInterruptionTextV1("document.loading", "user", "en")).toContain("not made");
    expect(loadInterruptionTextV1("document.replaced", "user", "de")).toContain("nicht übernommen");
    expect([loadInterruptionTextV1("interactive-job.cancelled", "user", "en"), loadInterruptionTextV1("document.replaced", "tick", "en")]).toEqual([null, null]);
  });
});

describe("a job the program gave up", () => {
  it("is said for a change, with its name when known, and not for a view or pointer verb", () => {
    expect(loadInterruptionTextV1("interactive-job.worker-stalled", "user", "en")).toContain("could not be carried out");
    expect(loadInterruptionTextV1("interactive-job.worker-stalled", "user", "de", "Gruppieren")).toBe("„Gruppieren“ konnte nicht ausgeführt werden. Bitte versuche es noch einmal.");
    expect(loadInterruptionTextV1("interactive-job.worker-idle", "user", "en")).toBeNull();
  });
});
