/** 🧯️ A commit that is refused or ends in a fault is always shown, in the reader's language. */
import { describe, expect, it } from "vitest";
import { inputRefusalNotifiesV1, refusedCompletionNoticeV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

describe("refused commits", () => {
  it("shows a fault of any finished operation in English and German", () => {
    const completion = { fault: { fault: { code: "mutation.duplicate-id" } } };
    expect(refusedCompletionNoticeV1(completion, "en-GB")).toContain("was not made (mutation.duplicate-id)");
    expect(refusedCompletionNoticeV1(completion, "de")).toContain("nicht durchgeführt (mutation.duplicate-id)");
    expect(refusedCompletionNoticeV1({}, "en")).toBeNull();
    expect(refusedCompletionNoticeV1(null, "en")).toBeNull();
  });

  it("stays quiet for an attempt that a newer document overtook, since it is given again", () => {
    expect(refusedCompletionNoticeV1({ fault: { fault: { code: "interactive-job.stale" } } }, "en")).toBeNull();
  });

  it("shows a refused tool press although a gesture sent it, and stays quiet for a hover", () => {
    const outcome = { kind: "refused", inputSeq: 1, reason: "completion-unconfirmed", retryable: false } as const;
    const gesture = { inputSeq: 1, origin: "gesture", windowId: "w", causedBy: null } as unknown as Parameters<typeof inputRefusalNotifiesV1>[1];
    expect(inputRefusalNotifiesV1(outcome, gesture, "worldPointerUp")).toBe(true);
    expect(inputRefusalNotifiesV1(outcome, gesture, "interactionHover")).toBe(false);
  });
});
