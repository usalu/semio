/**
 * 🫳️ The TypeScript twin of
 * `⚙️EngineCanvas/🧪️tests/🫳️node-graph-gestures/🦀️.rs`. Both read the SAME neutral fixture
 * (`🧑‍🎨engine/🧫️fixtures/🫳️node-graph-gestures/🔣️.json`): the Rust law drives the REAL wgpu pointer
 * entries over the REAL `FlowHost` and asserts what each gesture published; this one pins the two
 * halves a Rust law cannot reach.
 *
 * 1. THE VOCABULARY. wgpu hand-builds every `nodeGraphEdit` sub-operation into a bounded action, so
 *    nothing in Rust catches it drifting from the shape the GUEST decodes. Each operation's name and
 *    field names are read out of the ONE row decoder every guest shares (`🛠️tool-machine`
 *    `NodeGraphEditRow::from_row`, `closed(&[…])`) and out of React's
 *    `NodeGraph`, never restated here — a rename on either side fails this test instead of silently
 *    splitting the two renderers.
 * 2. THE ADMISSION RULE. That a plain pointer move must not be priced like a mutation is a property
 *    of the dispatch code's SHAPE — no reservation before the change is known — and this pins that
 *    shape in the one file that owns it.
 *
 * Ticket 26/09/09/PROCEDURAL-3D-END-TO-END, lane `wgpu-node-graph-gestures`.
 */
import { readFileSync } from "node:fs";
import { NODE_DRAG_OPERATION, NODE_DRAG_ROW_FIELDS } from "@semio-tech/framework-tool-machine-rs/index";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

const suiteRoot = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(suiteRoot, "../../../../../../../..");
const engineRoot = resolve(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const canvasSource = resolve(engineRoot, "🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🦀️.rs");
const guestSource = resolve(repoRoot, "🧰️framework/🔨️modules/🛠️tool-machine/🦀️.rs");

type EditRow = Record<string, unknown>;
type FixtureCase = { readonly name: string; readonly rule: string; readonly gesture: Record<string, unknown>; readonly expectedEdits?: readonly EditRow[]; readonly expectedSelection?: readonly string[]; readonly expectedCameraMoves?: boolean };

const law = JSON.parse(readFileSync(resolve(engineRoot, "🧪️tests/🧫️fixtures/🫳️node-graph-gestures/🔣️.json"), "utf8")) as {
  readonly rules: Record<string, string>;
  readonly graph: Record<string, unknown> & { readonly freeInputs: readonly string[]; readonly wiredInputs: readonly string[]; readonly outputs: readonly string[] };
  readonly cases: readonly FixtureCase[];
  readonly operationFields: Record<string, readonly string[]>;
};

const canvas = readModuleTreeSource(canvasSource);
const guest = readModuleTreeSource(guestSource);

/** 🔗️ The field names the GUEST reads out of one `nodeGraphEdit` sub-operation: the closed field list its own match arm
 * declares (`action_row_fields(row, operation, &[…])`), less the discriminator. A node drag is the shared node-graph gesture
 * record (design §13.3 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING), which every guest decodes through the ONE
 * `NodeDragRecord::from_row`, so its fields are that record's closed row (`NODE_DRAG_ROW_FIELDS`) less the discriminator. */
const guestFields = (operation: string): readonly string[] => {
  if (operation === NODE_DRAG_OPERATION) return NODE_DRAG_ROW_FIELDS.filter((field) => field !== "operation");
  const arm = guest.slice(guest.indexOf(`"${operation}" =>`));
  const declared = /closed\(&\[([^\]]*)\]\)/u.exec(arm)?.[1] ?? "";
  return [...declared.matchAll(/"(\w+)"/gu)].map((match) => match[1]!).filter((field) => field !== "operation");
};

/** 🔌️ Splits a `"<nodeId>@<portId>"` endpoint — the one grammar the graph reports hover, picks and wire ends in. */
const splitEndpoint = (endpoint: string): readonly [string, string] => {
  const at = endpoint.lastIndexOf("@");
  return [endpoint.slice(0, at), endpoint.slice(at + 1)];
};

describe("node graph gestures", () => {
  it("declares a rule for every case, and a case for every rule", () => {
    for (const testCase of law.cases) expect(law.rules[testCase.rule], testCase.name).toBeTruthy();
    const covered = new Set(law.cases.map((testCase) => testCase.rule));
    expect([...Object.keys(law.rules)].filter((rule) => !covered.has(rule) && rule !== "aChangedMovePublishesOnlyWhatChanged" && rule !== "aContentlessGestureDispatchesNothing")).toEqual([]);
  });

  it("names every sub-operation with the very fields the guest reads back", () => {
    for (const [operation, fields] of Object.entries(law.operationFields)) {
      expect([...fields].sort(), operation).toEqual([...guestFields(operation)].sort());
    }
  });

  it("writes each of those fields, under that name, in the ONE row encoder both renderers use", () => {
    const dag = ["🗃️model", "🕸️graph", "🧭️host"].map((node) => readModuleTreeSource(resolve(repoRoot, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/${node}/🦀️.rs`))).join("\n");
    const encoder = dag.slice(dag.indexOf("pub fn write_dag_graph_edit_rows"));
    const body = encoder.slice(0, encoder.indexOf("\n}\n"));
    for (const [operation, fields] of Object.entries(law.operationFields)) {
      const arm = body.slice(body.indexOf(`sink.text("operation", "${operation}")?`));
      expect(arm.length, operation).toBeLessThan(body.length);
      const armBody = arm.slice(0, arm.indexOf("}"));
      for (const field of fields) expect(armBody, `${operation}.${field}`).toMatch(new RegExp(`sink\\.(text|texts|number|integer)\\("${field}"`, "u"));
    }
    const boundedRows = readFileSync(resolve(dirname(canvasSource), "🕸️node-graph/🔗️screen-pointer-and-commit/🦀️.rs"), "utf8");
    expect(boundedRows).toContain("flow::dag::write_dag_graph_edit_rows(edits, &mut BoundedGraphEditRows(builder))?");
    expect(boundedRows).not.toContain('builder.string(Some("operation")');
  });

  it("expects every declared edit to carry exactly its operation's own fields", () => {
    for (const testCase of law.cases) {
      for (const edit of testCase.expectedEdits ?? []) {
        const operation = edit.operation as string;
        const declared = law.operationFields[operation];
        expect(declared, `${testCase.name}: ${operation}`).toBeTruthy();
        for (const key of Object.keys(edit)) {
          if (key === "operation") continue;
          expect(declared, `${testCase.name}: ${key}`).toContain(key);
        }
      }
    }
  });

  it("wires an output into an input that the authored graph really leaves free", () => {
    const wire = law.cases.find((testCase) => testCase.gesture.kind === "wire");
    const [from, to] = [wire!.gesture.from as string, wire!.gesture.to as string];
    expect(law.graph.outputs).toContain(from);
    expect(law.graph.freeInputs).toContain(to);
    expect(law.graph.wiredInputs).not.toContain(to);
    expect(splitEndpoint(from)[0]).not.toBe(splitEndpoint(to)[0]);
  });

  it("cuts a wire from an input the authored graph really has wired", () => {
    const cut = law.cases.find((testCase) => testCase.gesture.kind === "cut");
    expect(law.graph.wiredInputs).toContain(cut!.gesture.from as string);
  });

  it("decides what a gesture publishes BEFORE it reserves anything, so a plain hover reserves nothing", () => {
    const bounded = canvas.slice(canvas.indexOf("fn node_graph_bounded_publish"));
    const body = bounded.slice(0, bounded.indexOf("\n}\n"));
    const dispatchAt = body.indexOf("graph_interaction_dispatch(");
    const reserveAt = body.indexOf("input.reserve_actions(");
    expect(dispatchAt).toBeGreaterThan(-1);
    expect(reserveAt).toBeGreaterThan(dispatchAt);
    expect(body).toContain("if items == 0 {");
    expect(body).toContain("input.reserve_actions(items, items *");
    expect(law.rules.anUnchangedMoveCostsNothing).toContain("reserves NO action credit");
  });

  it("keeps the pre-reservation for the phases that can still mutate the graph", () => {
    const screen = canvas.slice(canvas.indexOf("fn node_graph_screen_pointer_into"));
    const body = screen.slice(0, screen.indexOf("\n}\n"));
    expect(body).toContain("let may_mutate = !matches!(intent.phase, flow::dag::DagPointerPhase::Move) || node_graph_gesture_is_screen_path(surface_id, None);");
    const guardAt = body.indexOf("if may_mutate {");
    expect(body.indexOf("input.reserve_actions(4,")).toBeGreaterThan(guardAt);
    expect(body.indexOf("input.reserve_actions(4,")).toBeLessThan(body.indexOf("apply_node_graph_screen_pointer"));
  });

  it("publishes a node drag as ONE relative gesture record on release, the way React's own fallback dispatches onNodeDragStop", () => {
    const dag = ["🗃️model", "🕸️graph", "🧭️host"].map((node) => readModuleTreeSource(resolve(repoRoot, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/${node}/🦀️.rs`))).join("\n");
    const plan = dag.slice(dag.indexOf("pub fn plan_graph_edits"));
    const body = plan.slice(0, plan.indexOf("\n    }\n"));
    expect(body).toContain("plan.drag.filter(|_| plan.previous_active && matches!(plan.next.gesture, DagProjectionGesture::Idle))");
    expect(body).toContain("DagGraphEdit::Move { gesture_id: dag_drag_gesture_id(drag.press), node_ids, dx: drag.dx, dy: drag.dy }");
    const reactGraph = readFileSync(resolve(engineRoot, "🧱️elements/🕸️NodeGraph/🔷️diagram-node/🟦️.tsx"), "utf8");
    const dragStop = reactGraph.slice(reactGraph.indexOf("onNodeDragStop={"));
    expect(dragStop.slice(0, dragStop.indexOf("onConnect="))).toContain("nodeDragRow(");
    expect(law.rules.aReleasedDragPublishesMove).toContain("once, on release");
    expect(law.rules.aClickIsNotAMove).toContain("zero-delta");
  });

  it("lets the HOST journal every content change a released gesture made, so no renderer publishes the fixture", () => {
    const hostRoot = resolve(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host");
    const authoring = readFileSync(resolve(hostRoot, "✏️host-authoring/🖱️reorganize-and-screen-pointer/🦀️.rs"), "utf8");
    const history = readFileSync(resolve(hostRoot, "🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs"), "utf8");
    const journal = "fn take_graph_edits_json(&mut self) -> String {";
    expect(authoring).toContain(journal);
    const answer = authoring.slice(authoring.indexOf(journal));
    const answerBody = answer.slice(0, answer.indexOf("\n    }\n"));
    expect(answerBody).toContain("self.dag.graph.take_graph_edits()");
    expect(answerBody).toContain("dag::dag_graph_edit_rows_json(&edits, refusal)");
    const commit = history.slice(history.indexOf("fn commit_gesture_history"));
    const commitBody = commit.slice(0, commit.indexOf("\n    }\n"));
    expect(commitBody).toContain("let journalled = self.gesture_journal_leaves(&baseline);");
    expect(commitBody).toContain("self.note_leaves(journalled);");
    expect(commitBody).toContain("if self.pending_leaves.is_empty() {\n                baseline.retire_cold();\n                return;");
    expect(commitBody).toContain("self.record_history_edit(baseline);");
    expect(commitBody).toContain("if let Err(refusal) = self.journal_gesture_moves(&baseline)");
    expect(commitBody).toContain("self.dag.graph.carry_journal_refusal(refusal);");
    expect(authoring).toContain("self.dag.graph.journal_port_insert(widget_id, side, index);");
    const reactGraph = readModuleTreeSource(resolve(engineRoot, "🧱️elements/🕸️NodeGraph/🟦️.tsx"));
    expect(reactGraph).not.toContain("commitFixture");
    expect(reactGraph).not.toContain("hostSnapshotChanged");
    expect(reactGraph).toContain("dispatchGraphEdits();");
    expect(law.rules.aContentlessGestureDispatchesNothing).toContain("dispatches NOTHING");
  });

  it("publishes the flow-graph viewport only after a camera gesture settles, not on every selection sync", () => {
    const reactGraph = readModuleTreeSource(resolve(engineRoot, "🧱️elements/🕸️NodeGraph/🟦️.tsx"));
    let searchFrom = 0;
    let emitCount = 0;
    while (searchFrom < reactGraph.length) {
      const at = reactGraph.indexOf("const emitInteractionState = useCallback", searchFrom);
      if (at < 0) break;
      emitCount += 1;
      const bodyEnd = reactGraph.indexOf("}, [", at);
      const body = reactGraph.slice(at, bodyEnd);
      expect(body, `emitInteractionState #${emitCount} must not replay nodeGraphViewport`).not.toContain("nodeGraphActions.viewport");
      searchFrom = at + 1;
    }
    expect(emitCount).toBeGreaterThanOrEqual(2);
    expect(reactGraph).toContain("publishCameraRef.current()");
  });

  it("classifies a surface point exactly once, and routes the gesture by that same answer", () => {
    const dag = ["🗃️model", "🕸️graph", "🧭️host"].map((node) => readModuleTreeSource(resolve(repoRoot, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/${node}/🦀️.rs`))).join("\n");
    const begins = dag.slice(dag.indexOf("pub fn screen_pointer_gesture_begins_at"));
    expect(begins.slice(0, begins.indexOf("\n}\n"))).toContain("screen_hit(viewport, graph, minimap, sx, sy).is_screen_path()");
    const hit = readModuleTreeSource(resolve(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/🦀️.rs"));
    expect(hit).toContain("pub fn is_draggable_body(&self) -> bool {");
    expect(hit).toContain("self.node_id.is_some() && !self.is_screen_path()");
    expect(law.rules.aBodyPressSelectsThatNode).toContain("is_draggable_body");
  });
});
