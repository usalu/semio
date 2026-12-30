import { describe, expect, it } from "bun:test";
import { calmByPollingV1, COMMIT_CALM_TURNS_V1 } from "../../../../🔌️PluginRuntime/🤫️commit-order/🟦️.ts";
import contract from "../../🔣️.json" with { type: "json" };
import { readFileSync } from "node:fs";
import { createHeldReportsV1, createOpeningInputGateV1, documentStateReportV1, documentWaitingReportV1, quietAfterLoadV1 } from "../../🟦️.ts";
import viewportReport from "./viewport-report.json" with { type: "json" };

const person = (action: string, origin = "user") => ({ action, origin, cancellation: false });
const everything = ["canvasPointerDown", "canvasPointerUp", "canvasPointerMove", "setCamera", "nudgeSelectionRight", "undo", "paste", "addLayer", "commitCheckpoint"];

describe("input while the shown document opens", () => {
  it("drops pointer, wheel, arrows, shortcuts, paste, menu commands and ticks, and lets the first press through once open", () => {
    const gate = createOpeningInputGateV1();
    for (const action of everything) expect(gate(person(action), true)).toBe("drop");
    expect(gate(person("setCamera", "tick"), true)).toBe("drop");
    expect(gate(person("canvasPointerDown"), false)).toBe("pass");
    expect(gate(person("canvasPointerUp"), false)).toBe("pass");
  });
  it("never delivers the moves and the release of a press that began while it opened", () => {
    const gate = createOpeningInputGateV1();
    gate(person("canvasPointerDown"), true);
    expect([gate(person("canvasPointerMove"), false), gate(person("canvasPointerUp"), false), gate(person("canvasPointerUp"), false)]).toEqual(["drop", "drop", "pass"]);
  });
  it("lets a cancellation through", () => {
    expect(createOpeningInputGateV1()({ action: "historyEditCancelReplay", origin: "user", cancellation: true }, true)).toBe("pass");
  });
});

describe("a view's state report while the shown document opens", () => {
  it("is delivered once, with its last value, and no input overtakes it", async () => {
    let opening = true;
    const delivered: number[] = [], reports = createHeldReportsV1(() => new Promise((resolve) => setTimeout(resolve, 1))), gate = createOpeningInputGateV1();
    const report = async (value: number) => { if (await reports.after("canvas", () => opening)) delivered.push(value); };
    const both = Promise.all([report(1), report(2)]);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(delivered).toEqual([]);
    opening = false;
    expect(gate({ action: "canvasPointerDown", origin: "user", cancellation: false }, opening || reports.pending())).toBe(reports.pending() ? "drop" : "pass");
    await both;
    expect([delivered, reports.pending()]).toEqual([[2], false]);
  });
  it("is classified: every tick a canvas sends is a state report", () => {
    const scene = readFileSync(new URL("../../../../📐️Canvas2dHost/🔶️scene/🟦️.tsx", import.meta.url), "utf8");
    const sent = [...scene.matchAll(/dispatch\("(\w+)", \{[^}]*\}, (?:"tick"|due\.origin)\)/g)].map((match) => match[1]);
    expect(sent.length).toBeGreaterThan(0);
    expect(sent.filter((action) => !documentStateReportV1(action!))).toEqual([]);
    expect(contract.stateReports).toContain("setCamera");
  });
});

it("holds viewport observations without confirming the opening camera", () => {
  expect(documentWaitingReportV1(viewportReport.action)).toBe(viewportReport.waits);
  expect(documentStateReportV1(viewportReport.action)).toBe(viewportReport.confirmsCamera);
});

describe("a program that stays busy after its load", () => {
  const guest = (answers: readonly ("more" | "idle" | "held")[]) => {
    let at = 0, polls = 0;
    return { polls: () => polls, ports: { poll: async () => { const answer = answers[Math.min(polls++, answers.length - 1)]!; return answer === "held" ? null : { moreWork: answer === "more" }; }, now: () => at, turn: async () => { at += 25; }, wait: (ms: number) => ms > 4 ? new Promise<void>(() => {}) : Promise.resolve().then(() => { at += ms; }) } };
  };
  const program = (of: ReturnType<typeof guest>) => ({ calmAfterLoad: (_instance: number, limit: number) => calmByPollingV1(of.ports, limit) });
  it("admits a program once it stayed calm for the turns in a row that count", async () => {
    const run = guest(["more", "held", "idle"]);
    expect(await quietAfterLoadV1(program(run), 1)).toBe(true);
    expect(run.polls()).toBe(2 + COMMIT_CALM_TURNS_V1);
  });
  it("is given up after the limit when it answers more-work for ever, before any operation is sent", async () => {
    const run = guest(["more"]);
    expect(await quietAfterLoadV1(program(run), 1, 500)).toBe(false);
    expect(run.polls()).toBe(20);
  });
});
