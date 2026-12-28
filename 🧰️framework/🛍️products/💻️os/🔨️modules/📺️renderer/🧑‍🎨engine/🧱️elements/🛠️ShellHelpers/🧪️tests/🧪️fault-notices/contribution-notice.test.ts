import { expect, it } from "vitest";
import corpus from "../🧫️fixtures/contribution-notice.json";
import { contributionFailureNoticeV1 } from "../../🧩️contributions/notice.ts";
import type { ContributionsPublishOutcome } from "../../🧩️contributions/🟦️.ts";

it("reports only current contribution failures and preserves guest fault identity", () => {
  for (const row of corpus) {
    expect(contributionFailureNoticeV1(row.outcome as ContributionsPublishOutcome, row.current, row.locale as "en" | "de", row.fault)).toEqual(row.expected);
  }
});
