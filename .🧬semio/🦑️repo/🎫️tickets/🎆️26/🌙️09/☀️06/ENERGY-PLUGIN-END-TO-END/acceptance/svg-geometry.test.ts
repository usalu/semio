/** 🧪️ Exercises SVG acceptance against independently authored valid and malformed XML. */
import {strict as assert} from "node:assert";
import {validateSvg} from "./svg-geometry.ts";
const svg = (body: string, viewBox = "0 0 10 10") => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}">${body}</svg>`;
const face = '<polygon points="0,0 4,0 4,3 0,3"/>';
assert.equal(validateSvg(svg(face)).valid, true);
for (const input of [
  svg(""), svg('<polygon points="0,0 1,1 2,2"/>'), svg(face + '<polygon points="1, 2,3"/>'),
  svg(face + '<polygon points="0,0 NaN,1"/>'), svg(face + '<polygon points="0,0 1000001,1"/>'),
  svg(face, "0 0 0 10"), svg(face).slice(0, -6), '<svg><polygon points="0,0 4,0 4,3"/></svg>',
]) assert.equal(validateSvg(input).valid, false, input);
console.log("SVG acceptance validator: valid elevation accepted; malformed geometry and XML refused");
