import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Matrix3, Vector2 } from "three";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { canvasTextBoundsV1 } from "../🟦️.ts";

test("text framing cases satisfy the shared schema", () => { expect(new Ajv().validate(schema, fixture)).toBe(true); });
for (const row of fixture.cases) test(row.name, () => {
  const context = { save() {}, restore() {}, measureText(line: string) {
    const [left, right, ascent, descent] = (row.metrics as Record<string, number[]>)[line]!;
    return { width: right, actualBoundingBoxLeft: left, actualBoundingBoxRight: right, actualBoundingBoxAscent: ascent, actualBoundingBoxDescent: descent };
  } } as unknown as CanvasRenderingContext2D;
  const result = canvasTextBoundsV1(row.layer as never, context);
  expect(result).toEqual(row.expected);
  if (result && row.name === "multiline rotation") {
    const matrix = new Matrix3().set(0,-1,100,1,0,0,0,0,1);
    for (const [x,y] of [[9,22],[22,22],[9,44],[22,44]]) {
      const p = new Vector2(x,y).applyMatrix3(matrix);
      expect(p.x).toBeGreaterThanOrEqual(result[0]); expect(p.x).toBeLessThanOrEqual(result[2]);
      expect(p.y).toBeGreaterThanOrEqual(result[1]); expect(p.y).toBeLessThanOrEqual(result[3]);
    }
  }
});

test("the session measures a new frame once and keeps navigation on later resizes", async () => {
  const { JsonLayersCanvasSession } = await import("../../🗂️layers-session/🟦️.ts");
  const row = fixture.cases[0]!, layers = [{ role: "meta", textFraming: true },row.layer];
  let calls = 0;
  const context = { save() {}, restore() {}, measureText(line: string) {
    calls++;
    const [left,right,ascent,descent] = (row.metrics as Record<string,number[]>)[line]!;
    return { width: right, actualBoundingBoxLeft:left, actualBoundingBoxRight:right, actualBoundingBoxAscent:ascent, actualBoundingBoxDescent:descent };
  } };
  const cameras: { x:number; y:number; zoom:number }[] = [];
  const request = { revision: 1, bounds: [56,9,56,9] as const, padding: 10 };
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x:0,y:0,zoom:1 }, camera => cameras.push(camera), undefined, () => request);
  Object.assign(session, { ctx: context, canvas: { ownerDocument: {} } });
  session.setSize(300,200,1);
  expect(calls).toBe(2);
  expect(cameras[0]!.x).toBe(67);
  expect(cameras[0]!.y).toBe(15.5);
  session.updateCamera({x:1,y:2,zoom:3});
  session.setSize(400,300,1);
  expect(calls).toBe(2);
  expect(cameras).toHaveLength(1);
});

test("loaded fonts update the frame only while its camera is still held", async () => {
  const { JsonLayersCanvasSession } = await import("../../🗂️layers-session/🟦️.ts");
  for (const moved of [false,true]) {
    const row = fixture.cases[0]!, layers = [{ role: "meta", textFraming: true },row.layer];
    let release!: () => void, calls = 0;
    const ready = new Promise<void>((resolve) => { release = resolve; });
    const context = { save() {}, restore() {}, measureText(line: string) {
      calls++;
      const [left,right,ascent,descent] = (row.metrics as Record<string,number[]>)[line]!;
      return { width: right, actualBoundingBoxLeft:left, actualBoundingBoxRight:right, actualBoundingBoxAscent:ascent, actualBoundingBoxDescent:descent };
    } };
    const fonts = { check: () => false, load: () => ready };
    const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x:0,y:0,zoom:1 }, () => {}, undefined, () => ({ revision: 1, bounds: [56,9,56,9], padding: 10 }));
    Object.assign(session, { ctx: context, canvas: { ownerDocument: { fonts } }, renderFrame: () => {} });
    session.setSize(300,200,1);
    expect(calls).toBe(2);
    if (moved) session.updateCamera({x:1,y:2,zoom:3});
    release();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(calls).toBe(moved ? 2 : 4);
  }
});
