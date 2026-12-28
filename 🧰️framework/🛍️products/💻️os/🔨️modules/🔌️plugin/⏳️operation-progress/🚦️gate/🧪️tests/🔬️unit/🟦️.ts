/** 🧪️ The progress gate and the Escape target against the shared cases, whose values are worked out by hand from the two constants; no library covers them. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { Announcer, announcementText, cancellable, escapeStep, escapeTarget, ProgressGate, type Announcement, type Target } from "../../🟦️.ts";

describe("operation progress gate", () => {
  for (const run of fixture.runs) test(run.name, () => {
    const gate = new ProgressGate();
    for (const offer of run.offers) expect(gate.offer(offer.atUs, offer)).toBe(offer.paint);
    expect(gate.visible()).toBe(run.visible);
  });
  for (const row of fixture.escape) test("escape: " + row.name, () => {
    expect(escapeTarget(row.targets as Target[], row.window)).toBe(row.expected);
  });
  for (const run of fixture.previews) test(run.name, () => {
    const gate = new ProgressGate();
    for (const offer of run.offers) expect(gate.offerPreview(offer.atUs, offer.sequence)).toBe(offer.paint);
    expect(gate.painted()).toBe(true);
    expect(gate.visible()).toBe(false);
  });
  for (const run of fixture.announcer) test(run.name, () => {
    const announcer = new Announcer();
    for (const step of run.events) {
      const said = step.event === "seen" ? announcer.seen(step.atUs!, step.id, "Divide", step.cancelling!) : step.event === "gone" ? announcer.gone(step.id) : announcer.completed(step.id, step.failed!);
      expect(said?.[0] ?? null).toBe(step.said);
    }
  });
  test("announcement sentences", () => {
    for (const row of fixture.texts) for (const locale of ["en", "de"] as const) expect(announcementText(locale, [row.said as Announcement, row.label])).toBe(row[locale]);
  });
  for (const row of fixture.order) test("escape order: " + row.name, () => {
    expect(escapeStep(row)).toBe(row.expected);
  });
  for (const row of fixture.cancel) test(row.name, () => {
    expect<string[]>(row.operations.filter((each) => cancellable(each.inputOnly, each.shown)).map((each) => each.verb)).toEqual(row.targets);
  });
});
