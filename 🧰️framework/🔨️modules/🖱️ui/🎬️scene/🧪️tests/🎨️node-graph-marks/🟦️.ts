import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "../../../../🛠️tool-machine/🧬️schema/🔣️node-graph-edit-rows/🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🕸️node-graph-marks/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🎨️node-graph-marks/🔣️.json" with { type: "json" };
import { NODE_GRAPH_MARK_TONES, NODE_GRAPH_SCENE_LANES, type NodeGraphScene, nodeGraphSceneFromLanes } from "../../🕸️node-graph/🟦️.ts";

const oracle = new Ajv({ strict: false }).compile(schema);

describe("Node graph marks", () => {
  test("the tones are the schema's, in precedence order, and Ajv admits exactly the declared shapes", () => {
    expect([...NODE_GRAPH_MARK_TONES] as string[]).toEqual(fixture.tones);
    expect(schema.definitions.tone.enum).toEqual(fixture.tones);
    expect(oracle({ marks: fixture.scene.marks, editRows: fixture.editRows })).toBe(true);
    expect(oracle({ marks: fixture.resolution.marks })).toBe(true);
    for (const refused of fixture.refusals) expect(oracle(refused)).toBe(false);
  });

  test("marks travel through their own lane and an unmarked scene gains no member", () => {
    const scene = fixture.scene as unknown as NodeGraphScene;
    const lane = NODE_GRAPH_SCENE_LANES.find((entry) => entry.lane === "marks")!;
    const restored = nodeGraphSceneFromLanes({ ...scene, marks: undefined }, new Map([[lane.bodyKey, JSON.stringify(scene.marks)]]));
    expect(restored.marks).toEqual(scene.marks);
    const { marks, ...bare } = scene;
    expect("marks" in nodeGraphSceneFromLanes(bare, new Map())).toBe(false);
  });

  test("every row a canvas opts in to is a node graph edit row", () => {
    const row = new Ajv({ strict: false }).compile(rows);
    for (const value of [...fixture.palette.map((entry) => entry.row), ...fixture.wires.map((entry) => entry.row), fixture.deletion]) if (value) expect(row({ operations: [value] })).toBe(true);
  });
});
