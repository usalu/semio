import { describe, expect, test } from "vitest";
import { STYLING_MARK_PALETTES, STYLING_BOARD_PALETTES } from "@semio-tech/ui-styling";
import type { NodeGraphScene } from "@semio-tech/framework";
import fixture from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json";
import { graphOutline } from "../../♿️outline/🟦️.tsx";
import { flowMarksJson, resolveNodeGraphMarks } from "../🟦️.ts";

const scene = fixture.scene as unknown as NodeGraphScene;

describe("node graph marks in the browser", () => {
  test("several marks on one target resolve by precedence", () => {
    expect([...resolveNodeGraphMarks(fixture.resolution.marks as never).values()].sort((a, b) => a.target.localeCompare(b.target))).toEqual(fixture.resolution.expected);
  });

  test.each(fixture.tones)("a %s node is named with its label in the accessible outline", (tone) => {
    const node = graphOutline(scene).nodes.find((entry) => entry.id === tone)!;
    expect(node.mark).toBe(`${tone} node`);
  });

  test("wires and ports carry their labels, and unmarked scenes are unchanged", () => {
    expect(graphOutline(scene).wires[0]).toContain("removed wire");
    const { marks, ...bare } = scene;
    expect(graphOutline(bare as NodeGraphScene).nodes.some((node) => "mark" in node)).toBe(false);
  });

  test("Flow port targets become the engine's channel codes", () => {
    const nodes = [{ id: "n", x: 0, y: 0, width: 1, height: 1, inputs: [{ id: "number", code: "nm" }], outputs: [] }];
    const sent = JSON.parse(flowMarksJson({ nodes, marks: [{ target: "n@number", tone: "added" }, { target: "n", tone: "kept" }] }));
    expect(sent.map((mark: { target: string }) => mark.target)).toEqual(["n@nm", "n"]);
  });

  test("every tone keeps a 3:1 contrast against the canvas and the node ground in both themes", () => {
    const luminance = (rgb: readonly number[]) => rgb.slice(0, 3).map((channel) => channel / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i]!, 0);
    const hex = (value: string) => [1, 3, 5].map((at) => Number.parseInt(value.slice(at, at + 2), 16));
    for (const appearance of ["light", "dark"] as const) {
      const board = STYLING_BOARD_PALETTES[appearance];
      for (const [tone, color] of Object.entries(STYLING_MARK_PALETTES[appearance]))
        for (const ground of [board.rasterClear, board.nodeFill]) {
          const [low, high] = [luminance(hex(color)), luminance(ground)].sort((a, b) => a - b) as [number, number];
          expect((high + 0.05) / (low + 0.05), `${appearance} ${tone}`).toBeGreaterThanOrEqual(3);
        }
    }
  });
});
