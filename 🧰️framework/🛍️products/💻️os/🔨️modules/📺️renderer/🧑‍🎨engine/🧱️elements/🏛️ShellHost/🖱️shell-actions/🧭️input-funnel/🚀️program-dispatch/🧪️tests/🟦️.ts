import { expect, test } from "bun:test";
import { SemioFaultError } from "@semio-tech/framework";
import labels from "../🔣️.json" with { type: "json" };
import { dispatchProgramAction } from "../🟦️.ts";

type Row = Readonly<{ applied?: boolean }>;
type Entries = Record<string, Row>;

async function press(verb: "undo" | "redo", locale: "en" | "de", before: Entries, after: Entries) {
  let entries = before;
  let runs = 0;
  const notices: string[] = [];
  const stale = new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
  const outcome = await dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text) },
    historyStore: { get: () => ({ "p#1": { entries } }) },
    refreshHistorySnapshot: async () => { entries = after; },
    plugin: { handleAction: async () => { runs += 1; throw stale; } },
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: verb },
    entry: { provenance: { origin: "user", inputSeq: 1 } },
    dispatchExtraInstances: [],
    dispatchViewState: {},
    uiLocale: locale,
    observeLocalInteraction: () => {},
    applied: () => ({ kind: "applied" }),
    refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  return { kind: (outcome as { kind: string }).kind, runs, notices };
}

test("a stale undo or redo counts as applied when the history moved, and is never rerun", async () => {
  expect(await press("undo", "en", { "edit:1": {} }, { "edit:1": { applied: false } })).toEqual({ kind: "applied", runs: 1, notices: [] });
  expect(await press("redo", "en", { "edit:1": { applied: false } }, { "edit:1": { applied: true } })).toEqual({ kind: "applied", runs: 1, notices: [] });
});

test("an undo of an edit the projection had not shown yet counts as done", async () => {
  expect(await press("undo", "en", { "edit:1": {} }, { "edit:1": {}, "edit:2": { applied: false } })).toEqual({ kind: "applied", runs: 1, notices: [] });
});

test("a stale undo or redo that left the history as it was is told as not done, in the person's language", async () => {
  for (const locale of ["en", "de"] as const) {
    expect(await press("undo", locale, { "edit:1": {} }, { "edit:1": {}, "edit:2": {} })).toEqual({ kind: "refused", runs: 1, notices: [labels.notTraversed.undo[locale]] });
    expect(await press("redo", locale, { "edit:1": { applied: false } }, { "edit:1": { applied: false } })).toEqual({ kind: "refused", runs: 1, notices: [labels.notTraversed.redo[locale]] });
  }
});
