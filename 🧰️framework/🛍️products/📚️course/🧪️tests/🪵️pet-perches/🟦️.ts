/** 🪵️ The pets' perches as data: `🧬️schema/🪵️pet-perches/🔣️.json` is valid against its own schema, its layouts partition every width from 0 up without a gap or an overlap, each layout's lane is the one the page keeps clear (`--course-pets-lane` of the footer styles at the same widths), and the constants the glue hands the pets' layer are the data's own.
 *
 * @see ../../🧬️schema/🪵️pet-perches/🔣️.json
 * @see ../../🎯️targets/⚛️react/🎨️styles/⚖️footer-and-forced-colors/🎨️.css
 */

import Ajv2020 from "ajv/dist/2020";
import { describe, expect, it } from "vitest";
import { COURSE_PET_CONTROLS, COURSE_PET_KEEPOUTS, COURSE_PET_LAYOUTS, COURSE_PET_SURFACES } from "@semio-tech/course-react";
import perchSchema from "../../🧬️schema/🪵️pet-perches/🔣️.json";
import footerCss from "../../🎯️targets/⚛️react/🎨️styles/⚖️footer-and-forced-colors/🎨️.css?raw";

const { default: plan, ...schema } = perchSchema;
const REM = 16;

/** 📏️ The lane `--course-pets-lane` the footer styles keep at `width`: the base rule, then each `max-width` query that holds. */
function laneAt(width: number): string {
  let lane = /\.course-app\.course-app\[data-pets-lane\]\s*\{[^}]*--course-pets-lane:\s*([0-9.]+rem)/u.exec(footerCss)?.[1] ?? "";
  for (const query of footerCss.matchAll(/@media \(max-width: (\d+)px\)\s*\{\s*\.course-app\.course-app\[data-pets-lane\]\s*\{[^}]*--course-pets-lane:\s*([0-9.]+rem)/gu)) if (width <= Number(query[1])) lane = query[2]!;
  return lane;
}

describe("🪵️ pet perches", () => {
  it("is valid against its schema", () => {
    const check = new Ajv2020({ strict: false }).compile(schema);
    expect(check(plan), JSON.stringify(check.errors)).toBe(true);
  });

  it("plans every width from 0 up for exactly one layout, narrowest first", () => {
    const layouts = plan.layouts as readonly { id: string; from: number; to?: number }[];
    expect(layouts[0]!.from).toBe(0);
    layouts.forEach((layout, at) => {
      const next = layouts[at + 1];
      if (next === undefined) expect(layout.to, `${layout.id} is the widest`).toBeUndefined();
      else expect(layout.to! + 1, `${layout.id} ends where ${next.id} starts`).toBe(next.from);
    });
    for (const width of [0, 1, 319, 320, 375, 767, 768, 1023, 1024, 1440, 2560, 10_000]) expect(layouts.filter((layout) => width >= layout.from && (layout.to === undefined || width <= layout.to)).length, `${width}px`).toBe(1);
  });

  it("keeps the lane the footer styles keep at every layout's widths", () => {
    for (const layout of COURSE_PET_LAYOUTS) for (const width of [layout.from, layout.to ?? 2560]) expect(laneAt(width), `${layout.id} at ${width}px`).toBe(layout.lane);
    for (const layout of COURSE_PET_LAYOUTS) expect(Number.parseFloat(layout.lane) * REM, `${layout.id} lane in px`).toBeGreaterThan(40);
  });

  it("reserves the lane under the main area where the data says so and nowhere on a phone", () => {
    const phone = /@media \(max-width: 767px\), \(pointer: coarse\) and \(max-height: 499px\) and \(max-width: 1023px\) \{[\s\S]*?\.course-app\.course-app\[data-bars\] > #course-main \{\s*margin-block-end: ([^;]+);/u.exec(footerCss)?.[1];
    expect(phone).toBe("calc(-1 * var(--course-band-bottom))");
    expect(footerCss).toMatch(/\.course-app\.course-app\[data-pets-lane\] > #course-main \{\s*margin-block-end: var\(--course-pets-lane\);/u);
    for (const layout of COURSE_PET_LAYOUTS as readonly { readonly id: string; readonly to?: number; readonly reserved: boolean }[]) expect(layout.reserved, layout.id).toBe((layout.to ?? Infinity) > 767);
  });

  it("hands the pets' layer the data's own floor, keep-outs and controls: the footer line is the one floor", () => {
    expect(COURSE_PET_SURFACES).toBe(plan.floor);
    expect(COURSE_PET_KEEPOUTS.split(", ")).toEqual(plan.keepouts);
    expect(COURSE_PET_CONTROLS.split(", ")).toEqual(plan.controls);
    expect(COURSE_PET_SURFACES).toBe(".course-app > footer");
  });
});
