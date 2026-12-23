/** ⚖️ The merge notice over the shared refused-withdrawal corpus, and its English and German labels. */
import { expect, test } from "bun:test";
import type { MergeReport } from "@semio-tech/framework";
import corpus from "../../../../../../../🏪️store/🧪️tests/🧫️fixtures/🔙️refused-withdrawal/🔣️.json" with { type: "json" };
import { collaborationDe, collaborationEn } from "../../../../../../../../../../🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts";
import { mergeNoticeV1 } from "../🟦️.ts";

const report = (worst: MergeReport["worst"]): MergeReport => ({ policy: "LaissezFaire", accepted: true, insertionIndex: 1, replayed: [], worst, conflict: null }) as unknown as MergeReport;

test("a later edit that no longer applies is announced in both languages", () => {
  const { worst, notice } = corpus.unreplayable;
  expect(mergeNoticeV1([], report(worst as MergeReport["worst"]))).toEqual({ ...notice, flagged: null } as ReturnType<typeof mergeNoticeV1>);
  expect(collaborationEn.conflict.replayFailed.label.normal).not.toBe(collaborationDe.conflict.replayFailed.label.normal);
});

test("a clean or merely informative withdrawal announces nothing", () => {
  expect(mergeNoticeV1([], report(null))).toBeNull();
  expect(mergeNoticeV1([], report("info"))).toBeNull();
  expect(mergeNoticeV1([], null)).toBeNull();
});
