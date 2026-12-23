/** 🧪️ The content replay and its undo against the committed vector and the shared cases, with Ajv as the third-party witness of the
 * payload schema and `fast-json-patch` as the witness that undo restores the document. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { applyPatch, compare } from "fast-json-patch";
import { changeLayerContent, invertChangeLayerContent, type ChangeLayerContent, type ContentNode } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import content from "../../../🔤️content/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import before from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/📸️snapshot/⬅️before/🔣️.json";
import after from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/📸️snapshot/➡️after/🔣️.json";
import committed from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/🦠️mutation/🔣️.json";

const validate = new Ajv({ strict: false }).addSchema(content).compile(schema);
const start = () => [{ id: fixture.layerId, kind: "pixel", ...structuredClone(fixture.base) }] as unknown as ContentNode[];
const assets = new Set(fixture.assets);

describe("change-layer-content", () => {
  test("the committed vector turns the text into pixels and undoes", () => {
    const layers = before.layers as unknown as ContentNode[];
    const mutation = committed as unknown as ChangeLayerContent;
    expect(validate(committed)).toBe(true);
    const produced = changeLayerContent(layers, assets, mutation)!;
    expect(produced).toEqual(after.layers as unknown as ContentNode[]);
    expect(changeLayerContent(produced, assets, invertChangeLayerContent(layers, mutation)!)).toEqual(layers);
  });

  test.each(fixture.cases)("$name", ({ outcome, name: _name, ...rest }) => {
    const mutation = { layerId: fixture.layerId, ...rest } as unknown as ChangeLayerContent;
    expect(validate({ mutation: "changeLayerContent", ...mutation })).toBe(true);
    const produced = changeLayerContent(start(), assets, mutation);
    if (outcome === "refused") return void expect(produced).toBeUndefined();
    const undone = changeLayerContent(produced!, assets, invertChangeLayerContent(start(), mutation)!)!;
    expect(applyPatch(structuredClone(produced!), compare(produced!, start())).newDocument).toEqual(undone);
  });
});
