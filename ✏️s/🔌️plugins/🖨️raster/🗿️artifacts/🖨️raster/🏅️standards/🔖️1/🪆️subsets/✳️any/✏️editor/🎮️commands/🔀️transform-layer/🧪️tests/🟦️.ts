/** 🧪️ The neutral placement rows against Sharp's affine transform of a probe pixel, and the command schema. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import _ from "lodash";
import sharp from "sharp";

import { compose, type TransformControlsV1 } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🔁️resample/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("the command schema admits every row and refuses an unknown control", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const row of fixture.cases) expect(validate({ layerId: "ink", controls: row.controls })).toBe(true);
  expect(validate({ layerId: "ink", controls: { shear: 1 } })).toBe(false);
});

test("composing the controls with the placement gives the expected placement", () => {
  const { x, y, a, b, c, d } = fixture.placement;
  for (const row of fixture.cases) {
    const [ma, mb, mc, md, me, mf] = compose(row.controls as TransformControlsV1);
    const actual = { x: ma * x + mc * y + me, y: mb * x + md * y + mf, a: ma * a + mc * b, b: mb * a + md * b, c: ma * c + mc * d, d: mb * c + md * d };
    for (const key of ["x", "y", "a", "b", "c", "d"] as const) expect(actual[key]).toBeCloseTo(row.expected[key], 9);
  }
});

test("Sharp's affine maps a probe pixel where the expected linear part sends it", async () => {
  for (const row of fixture.cases) {
    const { a, b, c, d } = row.expected;
    const probe = Buffer.alloc(5 * 5);
    probe[2 * 5 + 4] = 255;
    const { data, info } = await sharp(probe, { raw: { width: 5, height: 5, channels: 1 } }).affine([a, c, b, d], { interpolator: "nearest", background: "#000000" }).toColourspace("b-w").raw().toBuffer({ resolveWithObject: true });
    const at = data.indexOf(255);
    const corners = [[0, 0], [5, 0], [0, 5], [5, 5]].map(([u, v]) => [a * u! + c * v!, b * u! + d * v!]);
    const left = Math.min(...corners.map(corner => corner[0]!)), top = Math.min(...corners.map(corner => corner[1]!));
    expect(Math.abs((at % info.width) + 0.5 - (a * 4.5 + c * 2.5 - left))).toBeLessThanOrEqual(1);
    expect(Math.abs(Math.floor(at / info.width) + 0.5 - (b * 4.5 + d * 2.5 - top))).toBeLessThanOrEqual(1);
  }
});

test("lodash derives the refused group rows, and composing the move gives the accepted placement", () => {
  const [{ controls }] = fixture.cases as [(typeof fixture.cases)[number]];
  const [, , , , moveX, moveY] = compose(controls as TransformControlsV1);
  for (const { name, groupLocked, childLocked, expected } of fixture.groupCases) {
    expect(_.some([groupLocked, childLocked]), name).toBe(expected === "raster-layer-locked");
    if (typeof expected === "object") expect(expected, name).toEqual({ x: fixture.placement.x + moveX, y: fixture.placement.y + moveY });
  }
});
