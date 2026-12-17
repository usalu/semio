import { describe, expect, it, vi } from "vitest";
import { syncShellLabelLocale } from "../../🏷️labels/🟦️.tsx";
import { guestRefusalFaultV1, settledFaultNoticeV1, undeclaredInteractionFaultV1 } from "../../🛣️route-and-chrome/🟦️.tsx";
import fixture from "../🧫️fixtures/🚫️guest-refusal.json";
import { dispatchDirectBrowserActorAction } from "../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";


describe("a guest refusal the actor reports as a rejected-result reason", () => {
  for (const row of fixture.cases) {
    it(`${row.name}: typed fault and localized notice in en and de`, () => {
      expect(guestRefusalFaultV1(row.reason)).toEqual(row.fault);
      for (const locale of ["en", "de"] as const) {
        syncShellLabelLocale(locale);
        const notice = settledFaultNoticeV1(guestRefusalFaultV1(row.reason)!, { faultNotices: [] }, "native");
        expect(notice.text).toBe(row[locale]);
        expect(notice.code).toBe(row.fault.code);
      }
    });
  }
  it("an undeclared refusal prints its code and cause to the console", () => {
    const refusal = fixture.cases.find((row) => row.fault.code === "interactive-job.worker-continuation")!;
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      settledFaultNoticeV1(guestRefusalFaultV1(refusal.reason)!, { faultNotices: [] }, "native");
      expect(error.mock.calls[0]![0]).toBe(`undeclared refusal ${refusal.fault.code}: ${(refusal.fault as { message: string }).message}`);
    } finally { error.mockRestore(); }
  });
  it("reads nothing else as a guest refusal", () => {
    for (const reason of fixture.notGuestRefusals) expect(guestRefusalFaultV1(reason)).toBeNull();
  });

  it("refuses an interaction verb naming a value the app never declared, and passes every declared one", () => {
    for (const row of fixture.undeclared) expect(undeclaredInteractionFaultV1(fixture.app as never, row.action, row.args)).toEqual(row.fault);
  });
  it("keeps the localized notice in the direct dispatch refusal", async () => {
    const row = fixture.undeclared[0]!;
    for (const locale of ["en", "de"] as const) {
      syncShellLabelLocale(locale);
      const notices: string[] = [];
      const outcome = await dispatchDirectBrowserActorAction({
        targetSession: { app: fixture.app }, action: { action: row.action, args: row.args },
        uiTerminologyRef: { current: "native" }, directBrowserActor: null,
        core: { showTransientNotice: (text: string) => notices.push(text) },
        refuse: (reason: string, detail: string, notified: boolean) => ({ reason, detail, notified }),
      } as never);
      expect(outcome).toEqual({ reason: "dispatch-failed", detail: row.fault!.code + ": " + notices[0], notified: true });
      expect(notices[0]).toBe(settledFaultNoticeV1(row.fault!, fixture.app as never, "native").text);
    }
  });

});
