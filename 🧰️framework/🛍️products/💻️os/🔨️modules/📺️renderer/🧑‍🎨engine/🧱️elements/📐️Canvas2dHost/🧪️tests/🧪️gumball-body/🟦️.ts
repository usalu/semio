// #region 🧲️Header
/** 🧱️ The Canvas2d gumball body grab: a press inside a selected body and on no handle opens a free move of the selection, streamed and
 * committed as ONE translate over both axes; the net offset is re-derived with the third-party `gl-matrix`. */
// #endregion 🧲️Header

import Ajv from "ajv";
import { vec2 } from "gl-matrix";
import { describe, expect, it } from "vitest";
import corpus from "../🧫️fixtures/🧫️gumball-body/🔣️.json" with { type: "json" };
import metaSchema from "../../🧬️schema/🔣️gumball-meta/🔣️.json" with { type: "json" };
import { canvas2dGumballBegin, canvas2dGumballDrag, canvas2dGumballHandleAt, canvas2dGumballRelease, type Canvas2dGumballMeta, type Canvas2dGumballView } from "../../🧭️gumball/🟦️.tsx";

const meta = corpus.layer.gumball as unknown as Canvas2dGumballMeta;
const view: Canvas2dGumballView = { camera: corpus.camera, viewportWidth: corpus.viewport.width, viewportHeight: corpus.viewport.height };

describe("canvas2d gumball body grab", () => {
  it("validates against the gumball meta schema", () => {
    const validate = new Ajv({ strict: false }).compile(metaSchema);
    expect(validate(corpus.layer), JSON.stringify(validate.errors)).toBe(true);
  });

  for (const entry of corpus.cases) {
    it(entry.name, () => {
      const armed = "config" in entry ? { ...meta, config: entry.config } : meta;
      expect(canvas2dGumballHandleAt(armed, view, entry.press.x, entry.press.y)).toBe(entry.handle);
    });
  }

  it("streams the cumulative offset of both axes and commits the whole of it", () => {
    const { press, release, stream, commit } = corpus.drag;
    const opened = canvas2dGumballBegin(meta, "moveBody", press.x, press.y);
    const step = canvas2dGumballDrag(opened, view, release.x, release.y);
    expect(step.dispatch).toEqual(stream);
    expect(canvas2dGumballRelease(step.gesture, view, release.x, release.y)).toEqual(commit);
    const net = vec2.scale(vec2.create(), vec2.sub(vec2.create(), vec2.fromValues(release.x, release.y), vec2.fromValues(press.x, press.y)), 1 / view.camera.zoom);
    expect([stream.args.dx, stream.args.dy]).toEqual([net[0], net[1]]);
  });
});
