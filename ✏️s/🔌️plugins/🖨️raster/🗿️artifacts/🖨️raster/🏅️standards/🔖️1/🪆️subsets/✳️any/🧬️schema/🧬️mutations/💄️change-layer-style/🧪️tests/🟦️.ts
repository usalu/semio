/** 🧪️ The layer style replay and its undo against the committed vector and the shared cases, with Ajv as the third-party witness
 * of the payload schema and `fast-json-patch` as the witness that undo restores the document. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { applyPatch, compare } from "fast-json-patch";
import { changeLayerStyle, invertChangeLayerStyle, type ChangeLayerStyle, type StyledNode } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import style from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import before from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/💄️change-layer-style/🌑️casts/📸️snapshot/⬅️before/🔣️.json";
import after from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/💄️change-layer-style/🌑️casts/📸️snapshot/➡️after/🔣️.json";
import committed from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/💄️change-layer-style/🌑️casts/🦠️mutation/🔣️.json";

const validate = new Ajv({ strict: false }).addSchema(style).compile(schema);
const start = () => structuredClone(fixture.layers) as unknown as StyledNode[];
const restored = (from: StyledNode[], to: StyledNode[]) => applyPatch(structuredClone(from), compare(from, to)).newDocument;

describe("change-layer-style", () => {
  test("the committed vector casts a shadow and undoes", () => {
    const layers = before.layers as unknown as StyledNode[];
    const mutation = committed as unknown as ChangeLayerStyle;
    expect(validate(committed)).toBe(true);
    const produced = changeLayerStyle(layers, mutation)!;
    expect(produced).toEqual(after.layers as unknown as StyledNode[]);
    expect(changeLayerStyle(produced, invertChangeLayerStyle(layers, mutation)!)).toEqual(layers);
  });

  test.each(fixture.cases)("$name", ({ outcome, layerId, style }) => {
    const mutation = { layerId, style } as unknown as ChangeLayerStyle;
    const produced = changeLayerStyle(start(), mutation);
    if (outcome === "refused") return void expect(produced).toBeUndefined();
    expect(validate({ mutation: "changeLayerStyle", ...mutation })).toBe(true);
    const undone = changeLayerStyle(produced!, invertChangeLayerStyle(start(), mutation)!)!;
    expect(undone).toEqual(restored(produced!, start()));
    expect(undone).toEqual(start());
  });
});
