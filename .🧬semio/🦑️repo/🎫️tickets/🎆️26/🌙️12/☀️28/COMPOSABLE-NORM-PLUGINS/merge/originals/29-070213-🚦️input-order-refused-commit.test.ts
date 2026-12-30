/** 🧯️ A commit that is refused or ends in a fault is always shown, in the reader's language. */
import { describe, expect, it } from "vitest";
import { inputActionNotifiesV1, inputRefusalNotifiesV1, refusedCompletionNoticeV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

describe("refused commits", () => {
  it("says a finished operation's fault in the framework's own English and German sentence, else its code", () => {
    const completion = { fault: { fault: { code: "mutation.too-large" } } };
    expect(refusedCompletionNoticeV1(completion, "en-GB")).toBe("Too much was changed at once, so nothing was changed. It works in smaller parts.");
    expect(refusedCompletionNoticeV1(completion, "de")).toBe("Zu viel wurde auf einmal geändert, daher wurde nichts geändert. In kleineren Teilen funktioniert es.");
    const unknown = { fault: { fault: { code: "norm.unheard-of" } } };
    expect(refusedCompletionNoticeV1(unknown, "en")).toContain("was not made (norm.unheard-of)");
    expect(refusedCompletionNoticeV1(unknown, "de")).toContain("nicht durchgeführt (norm.unheard-of)");
    expect(refusedCompletionNoticeV1({}, "en")).toBeNull();
    expect(refusedCompletionNoticeV1(null, "en")).toBeNull();
  });

  it("stays quiet for an attempt that a newer document overtook, since it is given again", () => {
    expect(refusedCompletionNoticeV1({ fault: { fault: { code: "interactive-job.stale" } } }, "en")).toBeNull();
  });

  it("distinguishes committing gestures from continuous input", () => {
    for (const [origin, action, expected] of [["gesture", "worldPointerUp", true], ["gesture", "worldPointerMove", false], ["gesture", "interactionHover", false], ["user", "worldPointerMove", true], ["tick", "frame", false]] as const) expect(inputActionNotifiesV1(origin, action)).toBe(expected);
  });

  it("shows a refused tool press although a gesture sent it, and stays quiet for a hover", () => {
    const outcome = { kind: "refused", inputSeq: 1, reason: "completion-unconfirmed", retryable: false } as const;
    const gesture = { inputSeq: 1, origin: "gesture", windowId: "w", causedBy: null } as unknown as Parameters<typeof inputRefusalNotifiesV1>[1];
    expect(inputRefusalNotifiesV1(outcome, gesture, "worldPointerUp")).toBe(true);
    expect(inputRefusalNotifiesV1(outcome, gesture, "interactionHover")).toBe(false);
  });
});
