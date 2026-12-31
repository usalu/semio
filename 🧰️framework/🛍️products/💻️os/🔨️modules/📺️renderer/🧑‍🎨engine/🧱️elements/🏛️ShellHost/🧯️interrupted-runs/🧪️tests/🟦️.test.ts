/** 🧯️ LAW: a run that a reload or restart interrupted stays visible and can be started again. Language-agnostic corpus
 * `🧫️fixtures/🔣️.json`; ajv checks the events against the schema and SQLite folds the same journal independently.
 * @see ../🟦️.ts */
import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import Ajv from "ajv";
import corpus from "../🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { commitInterruptedRunEventV1, INTERRUPTED_RUN_LOG_EVENTS_MAXIMUM, interruptedRunOfferV1, interruptedRunRestartV1, readInterruptedRunEventsV1, replayInterruptedRunEventsV1, toolRunPanelUnfinishedV1, type InterruptedRunEventV1, type InterruptedRunLogPortV1, type InterruptedRunMarkerV1 } from "../🟦️.ts";

const row = (marker: InterruptedRunMarkerV1) => ({ documentId: marker.documentId, session: marker.session, label: marker.label, toolId: marker.toolId });

const memory = (): InterruptedRunLogPortV1 => {
  let held: string | undefined;
  return { read: () => held, write: (value) => void (held = value) };
};

const oracle = (events: readonly InterruptedRunEventV1[]) => {
  const database = new Database(":memory:");
  database.run("create table marker (pluginId text, appId text, documentId text, session text, label text, toolId text)");
  for (const event of events) {
    const at = [event.pluginId, event.appId, event.documentId];
    const drop = "delete from marker where pluginId = ? and appId = ? and documentId = ? and label = ?";
    if (event.mutation === "dismissInterruptedRun") {
      database.run(drop, [...at, event.label]);
      continue;
    }
    database.run("delete from marker where session = ?", [event.session]);
    for (const label of [...event.runs.map((run) => run.label), ...(event.ended ?? [])]) database.run("delete from marker where pluginId = ? and appId = ? and label = ?", [event.pluginId, event.appId, label]);
    for (const run of event.runs) database.run("insert into marker values (?, ?, ?, ?, ?, ?)", [...at, event.session, run.label, run.toolId]);
  }
  return database.query("select documentId, session, label, toolId from marker order by rowid").all();
};

describe("the interrupted tool run journal", () => {
  const valid = new Ajv().compile(schema);
  for (const scenario of corpus.journal) {
    it(scenario.name, () => {
      const events = scenario.events as InterruptedRunEventV1[];
      for (const event of events) expect(valid(event)).toBe(true);
      const port = memory();
      for (const event of events) commitInterruptedRunEventV1(port, event);
      const markers = replayInterruptedRunEventsV1(readInterruptedRunEventsV1(port));
      expect<unknown>(markers.map(row)).toEqual(scenario.markers);
      expect<unknown>(oracle(events)).toEqual(scenario.markers);
      const offer = interruptedRunOfferV1(markers, corpus.program, (session) => !scenario.live.includes(session));
      expect<unknown>(offer === null ? null : row(offer)).toEqual(scenario.offer);
    });
  }
  it("stays bounded and folds to the same markers after compaction", () => {
    const port = memory();
    const observe = (session: string, labels: readonly string[]) => commitInterruptedRunEventV1(port, { mutation: "observeRuns", ...corpus.program, session, runs: labels.map((label) => ({ label, toolId: null })) });
    observe("kept", ["Kept"]);
    let last: readonly InterruptedRunMarkerV1[] = [];
    for (let index = 0; index < INTERRUPTED_RUN_LOG_EVENTS_MAXIMUM * 2; index += 1) last = observe("a", index % 2 === 0 ? ["Reconstruction"] : []);
    expect(readInterruptedRunEventsV1(port).length).toBeLessThanOrEqual(INTERRUPTED_RUN_LOG_EVENTS_MAXIMUM);
    expect(replayInterruptedRunEventsV1(readInterruptedRunEventsV1(port))).toEqual([...last]);
  });
});

describe("starting an interrupted run again", () => {
  for (const scenario of corpus.restart) {
    it(scenario.name, () => {
      const binding = {} as never;
      const marker = { ...corpus.program, ...scenario.marker };
      expect(interruptedRunRestartV1(marker, scenario.documentId, scenario.ready === null ? null : { ...scenario.ready, binding }) !== null).toBe(scenario.offered);
    });
  }
});

describe("what a rendered ToolRun panel says", () => {
  for (const scenario of corpus.panels) {
    it(scenario.name, () => {
      const read = toolRunPanelUnfinishedV1(scenario.body as never);
      expect([...read.labels]).toEqual(scenario.labels);
      expect(read.ready?.toolId ?? null).toBe(scenario.ready);
    });
  }
});
