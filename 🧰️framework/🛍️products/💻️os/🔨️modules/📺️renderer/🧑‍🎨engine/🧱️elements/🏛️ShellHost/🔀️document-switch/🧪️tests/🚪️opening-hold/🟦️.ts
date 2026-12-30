import { describe, expect, it } from "bun:test";
import isEqual from "lodash/isEqual";
import choices from "./owners.json";
import { START_WATCH_V1, createOpeningSignalsV1 } from "../../../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import { calmBeforeCameraV1, choiceAfterOpeningV1, createDocumentSwitchesV1, createHeldReportsV1, documentWaitingReportV1, coveredKeyV1, createOpeningStateV1, toldWhenDroppedV1, createOpeningInputGateV1, heldForOpeningV1 } from "../../🟦️.ts";
import commands from "./commands.json" with { type: "json" };

const { renewSignsV1 } = createOpeningSignalsV1();

const busyProgram = { calmAfterLoad: async () => false };

describe("an opening until its first camera is confirmed", () => {
  it("waits for calm only for the opening's own short time and then goes on", async () => {
    expect(renewSignsV1().calm).toBe(START_WATCH_V1.calm);
    expect(renewSignsV1(null, START_WATCH_V1.switchCalm).calm).toBe(1_000);
    for (const busy of [false, true]) expect(await calmBeforeCameraV1(busyProgram as never, 1, { calm: 5, busy })).toBeUndefined();
  });
});

describe("drawing while a drawing opens, then another opening", () => {
  it("does not close the next drawing's gate with a report still waiting for the one left behind", async () => {
    let waiting = true;
    const held = createHeldReportsV1(() => new Promise((resolve) => setTimeout(resolve, 1)));
    const report = held.after("7:window:setCamera", () => waiting);
    expect([held.pending(7), held.pending(8)]).toEqual([true, false]);
    waiting = false;
    expect(await report).toBe(true);
    expect(held.pending(7)).toBe(false);
  });
  it("lets the person's choice end a cover that never ends, but not an opening still under way", async () => {
    const switches = createDocumentSwitchesV1(), stuck = switches.begin("", "covering");
    expect(await choiceAfterOpeningV1(switches, () => true, 100, async () => {})).toBe(false);
    expect(await choiceAfterOpeningV1(switches, () => false, 100, async () => {})).toBe(true);
    expect([stuck.signal.aborted, switches.current()]).toEqual([true, null]);
  });
});

describe("the one state of an opening", () => {
  const press = { action: "canvasPointerDown", origin: "user", cancellation: false };
  it("is one uninterrupted interval over every phase, and the gate is open exactly when it ends", () => {
    const state = createOpeningStateV1(), switches = createDocumentSwitchesV1(), gate = createOpeningInputGateV1(), seen: boolean[] = [];
    state.subscribe(() => seen.push(state.active()));
    state.begin();
    const choice = switches.begin("Blank Drawing");
    for (const phase of [() => {}, () => choice.end(), () => {}, () => {}]) {
      phase();
      state.begin();
      expect([state.active(), gate(press, state.active())]).toEqual([true, "drop"]);
    }
    state.end();
    expect([seen, state.active(), gate(press, state.active())]).toEqual([[true, false], false, "pass"]);
  });
  it("drops expired opening choices according to the stored scope", () => {
    const state = createOpeningStateV1();
    const seen: string[] = [];
    let program = "book-1";
    let mounted = true;
    const owner = { program, windowId: "grid", currentProgram: () => program, windowIsCurrent: () => mounted };
    const choose = () => {
      state.begin();
      for (const kind of ["setActiveTool", "setActiveUtility", "exportDocument"]) {
        expect(state.keep(kind, () => seen.push(kind), owner)).toBe(true);
      }
    };
    choose();
    mounted = false;
    state.end();
    expect(seen).toEqual(["setActiveTool", "exportDocument"]);
    seen.length = 0;
    choose();
    program = "book-2";
    mounted = true;
    state.end();
    expect(seen).toEqual(["exportDocument"]);
  });

  it("keeps a tool per program and a utility per mounted window", () => {
    const state = createOpeningStateV1();
    const seen: string[] = [];
    state.begin();
    for (const step of choices.steps) expect(state.keep(step.kind, () => seen.push(step.value), { ...step, currentProgram: () => step.program, windowIsCurrent: () => true })).toBe(true);
    expect(state.keep("setActiveUtility", () => seen.push("orphan"), { program: "book-1", windowId: null, currentProgram: () => "book-1", windowIsCurrent: () => true })).toBe(false);
    state.end();
    state.end();
    expect(isEqual(seen, choices.expected)).toBe(true);
  });

  it("delivers the last choice of each kind made early, once, and never a stroke", () => {
    const state = createOpeningStateV1(), got: string[] = [];
    const owner = { program: "book", windowId: "page", currentProgram: () => "book", windowIsCurrent: () => true };
    expect(state.keep("setActiveTool", () => got.push("late"), owner)).toBe(false);
    state.begin();
    state.keep("setActiveTool", () => got.push("ellipse"), owner);
    state.keep("setActiveTool", () => got.push("rectangle"), owner);
    state.keep("setActiveUtility", () => got.push("pen"), owner);
    expect(state.keep("canvasPointerDown", () => got.push("stroke"))).toBe(false);
    expect(got).toEqual([]);
    state.end();
    state.end();
    expect(got).toEqual(["rectangle", "pen"]);
  });
});

describe("a report a view makes only once", () => {
  it("waits for the end of the opening, every part of it, and is never a choice a person has to repeat", async () => {
    expect(["registerSourceLayers", "setCamera", "addLayer"].map(documentWaitingReportV1)).toEqual([true, false, false]);
    expect(toldWhenDroppedV1("registerSourceLayers", "gesture")).toBe(false);
    let turns = 0;
    const reports = createHeldReportsV1(async () => { turns++; }), got: string[] = [];
    const report = async (part: string) => { if (await reports.after(`1:scene:registerSourceLayers:${part}`, () => turns < 6)) got.push(part); };
    await Promise.all([report("roof"), report("wall"), report("roof")]);
    expect(got.sort()).toEqual(["roof", "wall"]);
  });
});

describe("another document chosen while a report runs", () => {
  it("waits until the program has answered every running report, each counted once", async () => {
    const switches = createDocumentSwitchesV1(), releases = [switches.occupy(), switches.occupy()], got: string[] = [];
    const choice = choiceAfterOpeningV1(switches, () => false, 1_000, async () => {
      got.push("wait");
      if (got.length === 2) { releases[0]!(); releases[0]!(); }
      if (got.length === 4) releases[1]!();
    }).then((free) => got.push(`free ${free}`));
    await choice;
    expect(got).toEqual(["wait", "wait", "wait", "wait", "free true"]);
  });
});

describe("an input dropped while a drawing opens", () => {
  it("keeps an export asked early and says so for any other choice, never for a stroke or the program's own", () => {
    const state = createOpeningStateV1();
    state.begin();
    expect(state.keep("exportDocument", () => {})).toBe(true);
    expect(["addLayer", "undo"].map((action) => toldWhenDroppedV1(action, "user"))).toEqual([true, true]);
    expect([toldWhenDroppedV1("canvasPointerDown", "user"), toldWhenDroppedV1("canvasWheel", "user"), toldWhenDroppedV1("addLayer", "tick"), toldWhenDroppedV1("addLayer", "guest")]).toEqual([false, false, false, false]);
  });
});

describe("an opening that replaces the shown document", () => {
  it("is not over, and releases nothing kept, until the new document is bound", () => {
    const state = createOpeningStateV1(), got: string[] = [];
    state.begin();
    const release = state.hold();
    state.keep("exportDocument", () => got.push("export"));
    state.end();
    expect([state.active(), got]).toEqual([true, []]);
    release();
    release();
    expect([state.active(), got]).toEqual([false, ["export"]]);
  });
});

describe("a key pressed while the cover is up", () => {
  const key = (name: string, repeat = false) => ({ key: name, repeat }) as KeyboardEvent;
  const program = () => {
    const told: number[] = [], opening = createOpeningStateV1();
    opening.answers({ claim: (event) => (event.key === "r" ? "choice" : event.key === "Delete" ? "command" : null), tell: () => told.push(1) });
    return { told, opening };
  };
  it("passes a tool key on to the dispatcher, whose choice the opening keeps and delivers when it ends", () => {
    const { told, opening } = program(), delivered: string[] = [];
    opening.begin();
    expect(opening.key(key("r"))).toBe("pass");
    expect(opening.keep("setActiveUtility", () => delivered.push("rectangle"), { program: "draw", windowId: "canvas", currentProgram: () => "draw", windowIsCurrent: () => true })).toBe(true);
    opening.end();
    expect([delivered, told]).toEqual([["rectangle"], []]);
  });
  it("does not keep a command and says so, and says nothing for a key held from before or one nobody binds", () => {
    const { told, opening } = program();
    opening.begin();
    expect(opening.key(key("Delete"))).toBe("swallow");
    expect(told.length).toBe(1);
    expect([opening.key(key("r", true)), opening.key(key("F6"))]).toEqual(["swallow", "swallow"]);
    expect(told.length).toBe(1);
  });
  it("keeps nothing while another document is being switched to, and says so", () => {
    const { told, opening } = program();
    expect(opening.key(key("r"))).toBe("swallow");
    expect(told.length).toBe(1);
    expect(coveredKeyV1(key("r"), false, null)).toBe("swallow");
  });
});

describe("a shortcut pressed while a drawing opens", () => {
  const key = (name: string) => ({ key: name, repeat: false }) as KeyboardEvent;
  it("of the chrome acts at once, also while another document is switched to", () => {
    const told: number[] = [], opening = createOpeningStateV1();
    opening.answers({ claim: () => "chrome", tell: () => told.push(1) });
    expect(opening.key(key("p"))).toBe("pass");
    opening.begin();
    expect([opening.key(key("p")), told]).toEqual(["pass", []]);
  });
  it("is held for the commands that read the document or ask first, and for no other", () => {
    for (const [id, held] of commands.held as [string, boolean][]) expect([id, heldForOpeningV1(commands.app, id)]).toEqual([id, held]);
  });
  for (const row of commands.cases) it(`held commands ${row.name}`, () => {
    const opening = createOpeningStateV1(), ran: string[] = [], told: string[] = [];
    opening.begin();
    for (const id of commands.pressed) expect(opening.keep(id, () => ran.push(id), { program: "book-1", windowId: null, currentProgram: () => row.program, windowIsCurrent: () => true }, { live: () => row.live, tell: () => told.push(id) })).toBe(true);
    expect(ran).toEqual([]);
    opening.end();
    expect([ran, told.length]).toEqual([row.ran, row.told]);
  });
});
