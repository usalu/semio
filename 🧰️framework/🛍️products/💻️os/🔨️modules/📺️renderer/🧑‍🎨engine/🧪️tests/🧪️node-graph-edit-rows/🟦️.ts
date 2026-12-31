/** 🔗️ Node-graph edit rows (design §13.3): the closed row vocabulary every renderer dispatches as `nodeGraphEdit`
 * arguments, validated by Ajv against the framework schema. Renderer journal reading and flow add-node descriptors
 * retain their separate renderer fixtures; Rust guest decoders consume the same neutral row corpus.
 * @see 🧰️framework/🔨️modules/🛠️tool-machine/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json
 */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { flowAddWidgetArgs, nodeGraphEditRows } from "@semio-tech/framework-os-node-graph-rs/index";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

const engineRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const repoRoot = resolve(engineRoot, "../../../../../..");
const toolMachineRoot = resolve(repoRoot, "🧰️framework/🔨️modules/🛠️tool-machine");
const fixture = JSON.parse(readFileSync(resolve(toolMachineRoot, "🧪️tests/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json"), "utf8")) as {
  readonly accepted: readonly { readonly id: string; readonly row: Record<string, unknown> }[];
  readonly refused: readonly { readonly id: string; readonly row: Record<string, unknown> }[];
};
const journalFixture = JSON.parse(readFileSync(resolve(engineRoot, "🧪️tests/🧫️fixtures/🧫️node-graph-journal/🔣️.json"), "utf8")) as {
  readonly answers: readonly { readonly id: string; readonly json: string; readonly rows: readonly Record<string, unknown>[] }[];
};
const flowFixture = JSON.parse(readFileSync(resolve(engineRoot, "🧪️tests/🧫️fixtures/🧫️flow-add-widget/🔣️.json"), "utf8")) as {
  readonly addWidget: readonly { readonly id: string; readonly descriptor: string; readonly x: number; readonly y: number; readonly args: Record<string, unknown> }[];
};
const schema = JSON.parse(readFileSync(resolve(toolMachineRoot, "🧬️schema/🔣️node-graph-edit-rows/🔣️.json"), "utf8"));
const flowSchema = JSON.parse(readFileSync(resolve(engineRoot, "🧬️schema/🔣️flow-add-widget/🔣️.json"), "utf8"));
const ajv = new Ajv({ allErrors: true, strict: true });
ajv.addSchema(schema);
const validateRows = ajv.getSchema(schema.$id)!;
const validateAddWidget = ajv.compile(flowSchema);

describe("node-graph edit rows", () => {
  it("accepts every fixture row and refuses every refused one", () => {
    for (const { id, row } of fixture.accepted) expect(validateRows({ operations: [row] }), `${id}: ${JSON.stringify(validateRows.errors)}`).toBe(true);
    for (const { id, row } of fixture.refused) expect(validateRows({ operations: [row] }), id).toBe(false);
  });

  it("reads a host journal answer as its rows and nothing else", () => {
    for (const { id, json, rows } of journalFixture.answers) expect(nodeGraphEditRows(json), id).toEqual(rows);
    const accepted = fixture.accepted.map(({ row }) => row);
    expect(nodeGraphEditRows(JSON.stringify({ operations: accepted }))).toEqual(accepted);
  });

  it("turns a catalogue descriptor into the addWidget record the wgpu drop dispatches", () => {
    for (const { id, descriptor, x, y, args } of flowFixture.addWidget) {
      expect(flowAddWidgetArgs(descriptor, x, y), id).toEqual(args);
      expect(validateAddWidget(args), `${id}: ${JSON.stringify(validateAddWidget.errors)}`).toBe(true);
    }
  });

  it("never publishes the whole fixture from either React node-graph surface", () => {
    const reactGraph = readModuleTreeSource(resolve(engineRoot, "🧱️elements/🕸️NodeGraph/🟦️.tsx"));
    expect(reactGraph).not.toContain("setHostSnapshot");
    expect(reactGraph).not.toContain("commitFixture");
    expect(reactGraph).not.toContain("session.addWidget(");
    const wgpu = readModuleTreeSource(resolve(engineRoot, "🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🦀️.rs"));
    expect(wgpu).not.toContain("setHostSnapshot");
    expect(wgpu).toContain("flow::dag::write_dag_graph_edit_rows(edits, &mut BoundedGraphEditRows(builder))?");
    const pointerWriter = readFileSync(resolve(engineRoot, "🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🔗️screen-pointer-and-commit/🦀️.rs"), "utf8");
    const annotation = readFileSync(resolve(engineRoot, "🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🕸️node-graph/🗒️annotation-gestures/🦀️.rs"), "utf8");
    expect(pointerWriter).not.toContain('builder.string(Some("operation")');
    expect(annotation).toContain("input.reserve_actions(1, semio_ui_action::ACTION_ITEM_BYTE_CAPACITY)");
    expect(annotation).toContain('builder.begin_array(Some("operations"))');
    expect(annotation).toContain('if gesture.frame { "moveFrame" } else { "move" }');
    expect(annotation).toContain('builder.string(Some("operation"), "setNodeParam")');
    expect(annotation).not.toContain("setHostSnapshot");
    const dag = ["🗃️model", "🕸️graph", "🧭️host"].map((node) => readModuleTreeSource(resolve(repoRoot, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/${node}/🦀️.rs`))).join("\n");
    for (const operation of ["connect", "disconnect", "move", "setSlider", "insertPort"]) expect(dag).toContain(`sink.text("operation", "${operation}")?`);
  });
});
