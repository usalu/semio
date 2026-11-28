import { describe, expect, it } from "vitest";
import { syncShellLabelLocale } from "../../🏷️labels/🟦️.tsx";
import { guestRefusalFaultV1, settledFaultNoticeV1, undeclaredInteractionFaultV1 } from "../../🛣️route-and-chrome/🟦️.tsx";
import fixture from "../🧫️fixtures/🚫️guest-refusal.json";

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
  it("reads nothing else as a guest refusal", () => {
    for (const reason of fixture.notGuestRefusals) expect(guestRefusalFaultV1(reason)).toBeNull();
  });

  it("refuses an interaction verb naming a value the app never declared, and passes every declared one", () => {
    for (const row of fixture.undeclared) expect(undeclaredInteractionFaultV1(fixture.app as never, row.action, row.args)).toEqual(row.fault);
  });
});
