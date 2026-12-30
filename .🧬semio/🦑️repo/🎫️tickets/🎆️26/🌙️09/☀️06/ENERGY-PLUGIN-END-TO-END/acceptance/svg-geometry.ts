/** 🔍️ Independently checks the downloaded elevation XML and its projected coordinates. */
import {JSDOM} from "jsdom";

const NUMBER = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/iu;

/** 📐️ Validates the SVG viewport and every polygon; requires a face with nonzero projected area. */
export function validateSvg(text: string): {valid: boolean; detail: string} {
  try {
    const document = new JSDOM(text, {contentType: "image/svg+xml"}).window.document;
    const root = document.documentElement;
    if (root.localName !== "svg" || root.namespaceURI !== "http://www.w3.org/2000/svg") return {valid: false, detail: "not an SVG document"};
    const values = (root.getAttribute("viewBox") ?? "").trim().split(/\s+/u);
    if (values.length !== 4 || values.some(value => !NUMBER.test(value) || !Number.isFinite(Number(value))) || Number(values[2]) <= 0 || Number(values[3]) <= 0) return {valid: false, detail: "invalid viewBox"};
    const polygons = [...document.querySelectorAll("polygon")];
    let face = false;
    for (const polygon of polygons) {
      const pairs = (polygon.getAttribute("points") ?? "").trim().split(/\s+/u);
      const points: number[][] = [];
      for (const pair of pairs) {
        const coordinates = pair.split(",");
        if (coordinates.length !== 2 || coordinates.some(value => !NUMBER.test(value) || !Number.isFinite(Number(value)) || Math.abs(Number(value)) > 1_000_000)) return {valid: false, detail: "invalid polygon coordinate"};
        points.push(coordinates.map(Number));
      }
      if (points.length < 2) return {valid: false, detail: "polygon has fewer than two vertices"};
      const area = points.reduce((sum, point, index) => {
        const next = points[(index + 1) % points.length]!;
        return sum + point[0]! * next[1]! - next[0]! * point[1]!;
      }, 0);
      if (Math.abs(area) > 1e-9) face = true;
    }
    return {valid: polygons.length > 0 && face, detail: `${polygons.length} polygons`};
  } catch (error) {return {valid: false, detail: String(error)};}
}
