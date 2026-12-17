/** 📐️ Evaluates the authored affine rectangle and its padding independently in Three.js. */
import { expect, test } from "bun:test";
import { Box2, Matrix3, Vector2 } from "three";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📄️document/🧪️tests/🔣️.json";

test("the framed SVG uses the transformed original corners and inherited stroke alpha", () => {
    const [x, y, width, height] = fixture.rectangle;
    const [a, b, c, d, e, f] = fixture.affine;
    const affine = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
    const corners = [[x, y], [x + width, y], [x + width, y + height], [x, y + height]]
        .map(([px, py]) => new Vector2(px, py).applyMatrix3(affine));
    const bounds = new Box2().setFromPoints(corners);
    expect(corners.map(point => point.toArray())).toEqual(fixture.expected.corners);
    expect(bounds.getSize(new Vector2()).addScalar(32).toArray()).toEqual(fixture.expected.canvas);
    expect(new Vector2(16, 16).sub(bounds.min).toArray()).toEqual(fixture.expected.translation);
    expect(Math.fround(fixture.strokeAlpha * fixture.opacity)).toEqual(fixture.expected.strokeAlpha);
});
