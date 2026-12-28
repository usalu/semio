/** 🧰️ The tools of a window are visible from the start wherever its body has room for them beside the drawing. */
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import fixture from "./utility-start.cases.json";
import { windowUtilityBarOpensAtStartV1 } from "./🟦️.ts";

const fits = new Ajv().compile({ type: "object", properties: { bodyWidthPx: { type: "number", minimum: 2 * fixture.barWidthPx }, mobile: { const: false } }, required: ["bodyWidthPx", "mobile"] });

describe("utility bar at start", () => {
  it.each(fixture.cases)("opens $opens at $bodyWidthPx px, mobile $mobile", (row) => {
    expect(fits(row)).toBe(row.opens);
    expect(windowUtilityBarOpensAtStartV1(row.bodyWidthPx, fixture.barWidthPx, row.mobile)).toBe(row.opens);
  });

  it("opens on a desktop-wide body and stays behind its one button on a narrow one", () => {
    const at = (bodyWidthPx: number, mobile: boolean) => windowUtilityBarOpensAtStartV1(bodyWidthPx, 320, mobile);
    expect([at(1600, false), at(1024, false), at(640, false), at(639, false), at(375, true), at(1024, true), at(0, false)]).toEqual([true, true, true, false, false, false, false]);
  });
});
