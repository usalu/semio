/** 🧪️ What the move, free transform and crop tools read from the paint document. */
import { describe, expect, test } from "bun:test";
import { mat2d } from "gl-matrix";
import fixture from "./🧫️fixtures/🔣️.json";
import { documentCanvas, hidePreviewed, punchPreviewed, REMAINDER_KEY, spanBounds, transformSubjects, type SelectionSpans } from "../🟦️.ts";

const document = JSON.stringify(fixture.document), extents = JSON.stringify(fixture.assetExtents);

describe("transform subjects", () => {
  test("a layer's frame, parent matrix and picture placement", () => {
    const [subject] = transformSubjects(document, extents, [fixture.layer.id], "transformFree", "pixels", null);
    expect(subject!.frame).toEqual(fixture.layer.frame as never);
    expect(subject!.world).toEqual(fixture.layer.world as never);
    const oracle = mat2d.scale(mat2d.create(), mat2d.translate(mat2d.create(), mat2d.create(), [-fixture.layer.frame.width / 2, -fixture.layer.frame.height / 2]), [0.5, 0.5]);
    expect([...subject!.images[0]!.placement]).toEqual([...oracle]);
    expect([...subject!.images[0]!.placement]).toEqual(fixture.layer.picture);
  });
  test("crop starts from the document canvas, not from the layers", () => {
    expect(documentCanvas(document)).toEqual(fixture.canvas);
    expect(documentCanvas("{}")).toBeNull();
    expect(transformSubjects(document, extents, [fixture.layer.id], "transformCrop", "pixels", null)).toEqual([]);
  });
  test("selection bounds", () => expect(spanBounds(fixture.selection as SelectionSpans)).toEqual(fixture.spanBounds));
  test("previews hide a layer or swap its pixels and keep the rest", () => {
    expect(JSON.parse(hidePreviewed(document, ["p"])).layers[0].children[0].visible).toBe(false);
    const punched = JSON.parse(punchPreviewed(document, "p"));
    expect(punched.layers[0].children[0].imageKey).toBe(REMAINDER_KEY);
    expect(punched.canvas).toEqual(fixture.canvas);
    expect(punched.layers[0].id).toBe("g");
    expect(punched.layers[0].imageKey).toBeUndefined();
  });
});
