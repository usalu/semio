/** 🧪️ Layer styles against librsvg: its drop shadow filter for the shadow, its round-joined strokes for the outline. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import schema from "../../🧬️schema/🔣️.json";
import { layerStyleFault, type LayerStyle } from "../../🟦️.ts";
import { composeStyled, stylePlanes } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const { canvas, rect, color } = fixture;
const validate = new Ajv({ strict: false }).compile(schema);

const content = () => {
  const pixels = new Uint8Array(rect.width * rect.height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set(color, at);
  return { width: rect.width, height: rect.height, pixels };
};

function svg(style: LayerStyle): string {
  const { left, top, width, height } = rect;
  const box = `x="${left}" y="${top}" width="${width}" height="${height}"`;
  const fill = `<rect ${box} fill="rgb(${color.slice(0, 3).join(",")})"/>`;
  const line = style.outline;
  const stroke = (size: number) => `<rect ${box} fill="none" stroke="${line!.color.slice(0, 7)}" stroke-width="${size}" stroke-linejoin="round"/>`;
  const body = !line ? fill : line.position === "outside" ? stroke(line.width * 2) + fill : line.position === "center" ? fill + stroke(line.width) : `${fill}<g clip-path="url(#c)">${stroke(line.width * 2)}</g>`;
  const shadow = style.dropShadow;
  const filter = shadow ? `<filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="${canvas.width}" height="${canvas.height}" color-interpolation-filters="sRGB"><feDropShadow dx="${shadow.offsetX}" dy="${shadow.offsetY}" stdDeviation="${shadow.blur / 2}" flood-color="${shadow.color}" flood-opacity="${shadow.opacity}"/></filter>` : "";
  const region = `filterUnits="userSpaceOnUse" x="-64" y="-64" width="${canvas.width + 128}" height="${canvas.height + 128}" color-interpolation-filters="sRGB"`;
  const soft = (id: string, deviation: number, gain: number) => `<filter id="${id}" ${region}><feGaussianBlur stdDeviation="${deviation}"/><feComponentTransfer><feFuncA type="linear" slope="${gain}"/></feComponentTransfer></filter>`;
  const hole = (dx: number, dy: number) => `M-64 -64H128V128H-64Z M${left + dx} ${top + dy}h${width}v${height}h${-width}Z`;
  const inward = (id: string, colour: string, opacity: number, dx: number, dy: number) => `<g clip-path="url(#c)" opacity="${opacity}"><path d="${hole(dx, dy)}" fill="${colour}" fill-rule="evenodd" filter="url(#${id})"/></g>`;
  const outer = style.outerGlow, innerGlow = style.innerGlow, inner = style.innerShadow, flat = style.colorOverlay, ramp = style.gradientOverlay;
  const definitions = [
    outer ? soft("o", outer.size / 2, 2) : "", innerGlow ? soft("g", innerGlow.size / 2, 2) : "", inner ? soft("i", inner.blur / 2, 1) : "",
    ramp ? `<linearGradient id="r" x1="0" y1="0" x2="${ramp.angle === 90 ? 0 : 1}" y2="${ramp.angle === 90 ? 1 : 0}"><stop offset="0" stop-color="${ramp.from.slice(0, 7)}"/><stop offset="1" stop-color="${ramp.to.slice(0, 7)}"/></linearGradient>` : "",
  ].join("");
  const behind = outer ? `<g opacity="${outer.opacity}"><rect ${box} fill="${outer.color}" filter="url(#o)"/></g>` : "";
  const atop = [
    ramp ? `<rect ${box} fill="url(#r)"/>` : "", flat ? `<rect ${box} fill="${flat.color.slice(0, 7)}" fill-opacity="${Number.parseInt(flat.color.slice(7), 16) / 255}"/>` : "",
    innerGlow ? inward("g", innerGlow.color, innerGlow.opacity, 0, 0) : "", inner ? inward("i", inner.color, inner.opacity, inner.offsetX, inner.offsetY) : "",
  ].join("");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${canvas.width}" height="${canvas.height}"><defs><clipPath id="c"><rect ${box}/></clipPath>${filter}${definitions}</defs>${behind}<g${shadow ? ' filter="url(#f)"' : ""}>${body}</g>${atop}</svg>`;
}

const oracle = (style: LayerStyle) => sharp(Buffer.from(svg(style))).ensureAlpha().raw().toBuffer();
const premultiplied = (pixels: ArrayLike<number>, at: number) => [0, 1, 2].map(c => (pixels[at + c]! * pixels[at + 3]!) / 255).concat(pixels[at + 3]!);
const delta = (a: ArrayLike<number>, b: ArrayLike<number>, at: number) => {
  const left = premultiplied(a, at), right = premultiplied(b, at);
  return Math.max(...left.map((value, c) => Math.abs(value - right[c]!)));
};

describe("layer styles", () => {
  test.each(fixture.cases)("$name", async ({ style, samples }) => {
    expect(validate(style)).toBe(true);
    expect(layerStyleFault(style as LayerStyle)).toBeUndefined();
    const actual = composeStyled(content(), style as LayerStyle, canvas, rect.left, rect.top);
    const expected = await oracle(style as LayerStyle);
    let sum = 0, far = 0;
    for (let at = 0; at < actual.length; at += 4) {
      const value = delta(actual, expected, at);
      sum += value;
      if (value > 12) far++;
    }
    expect(sum / (canvas.width * canvas.height)).toBeLessThanOrEqual(1);
    expect(far).toBeLessThanOrEqual(16);
    expect(samples.length).toBeGreaterThan(0);
    for (const [x, y, ...rgba] of samples as number[][]) {
      const at = (y! * canvas.width + x!) * 4;
      expect([...actual.slice(at, at + 4)]).toEqual(rgba);
      expect(delta(actual, expected, at)).toBeLessThanOrEqual(6);
    }
  });

  test("the layer opacity fades content and styles together", () => {
    const style = fixture.cases[2]!.style as LayerStyle;
    const full = composeStyled(content(), style, canvas, rect.left, rect.top);
    const half = composeStyled(content(), style, canvas, rect.left, rect.top, 0.5);
    for (let at = 3; at < full.length; at += 4) expect(Math.abs(half[at]! - full[at]! / 2)).toBeLessThanOrEqual(0.5);
  });

  test("an empty style paints nothing around the content", () => {
    expect(stylePlanes(content(), {}).under.pixels.every(value => value === 0)).toBe(true);
  });

  test.each(fixture.refused)("refuses %o", style => {
    expect(validate(style)).toBe(false);
    expect(layerStyleFault(style as unknown as LayerStyle)).toBeDefined();
  });
});
