// @vitest-environment node
/** 🌐️ The Semio idiom, measured in a browser: on every screen of the course, at 375x812, 768x1024, 1440x900 and 2560x1440, in both appearances, every visible element has square corners and no shadow, the cells of every shared-border owner touch within 1.5 px, every interactive element reaches its target size (48 px on coarse pointers), every region that scrolls is a `Scrollable`, desktop and tablet pages never scroll as a whole, the text reaches its contrast (our function agrees with axe-core) and the introduction never covers its target. Playwright's `boundingBox` is the twin of our geometry reading. Needs the dev page of the shared proctor (`IDIOM_BASE`, default `http://127.0.0.1:6061/`) and fails while any screen violates the idiom; `IDIOM_VIEWPORTS`, `IDIOM_SCHEMES` and `IDIOM_SCREENS` narrow a run.
 *
 * @see ./🧬️idiom.cases.json
 * @see ./📐️audit.mjs
 * @see ./🏃️run.mjs
 */

import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { counts, geometry, introduction, launch, matchingSelects, measure, schemes, viewports, type Browser, type Measured } from "./🏃️run.mjs";

let browser: Browser;
beforeAll(async () => { browser = await launch(); }, 120_000);
afterAll(async () => { await browser?.close(); });

const lines = (found: readonly Measured[], pick: (entry: Measured) => string[]): string[] => found.flatMap((entry) => pick(entry).map((line) => `${entry.screen}: ${line}`));

for (const vp of viewports()) {
  for (const scheme of schemes()) {
    describe(`🌐️ idiom ${vp.name} ${scheme}`, () => {
      let found: Measured[] = [];
      beforeAll(async () => { found = await measure(browser, vp, scheme); }, 900_000);

      it("has square corners and no shadow on every visible element", () => {
        expect(lines(found, (entry) => [...entry.radius, ...entry.shadow])).toEqual([]);
      });

      it("shares one seam between the cells of every owner: no gap or margin, at most 1.5 px apart", () => {
        expect(lines(found, (entry) => entry.gap)).toEqual([]);
      });

      it("keeps every text a cell padding away from the hairlines of its cell", () => {
        expect(lines(found, (entry) => entry.inset)).toEqual([]);
      });

      it("has no bordered box inset inside a bordered parent: a frame in a frame", () => {
        expect(lines(found, (entry) => entry.frame)).toEqual([]);
      });

      it("leaves no small gap: boxes that draw a border, a hairline or a fill sit flush or a cell padding apart, from each other and from the frame that holds them", () => {
        expect(lines(found, (entry) => entry.float)).toEqual([]);
      });

      it("draws one shared line, never two parallel borders within 3 px of each other", () => {
        expect(lines(found, (entry) => entry.double)).toEqual([]);
      });

      it("gives every grid cell the width of its column and every cell of one column of a wrapped row the same width", () => {
        expect(lines(found, (entry) => entry.track)).toEqual([]);
      });

      it("reads the same cell rectangles through Playwright's boundingBox", () => {
        expect(lines(found, (entry) => entry.boundingBoxMismatch)).toEqual([]);
      });

      it("never doubles the compositor overlay of a shared-border frame", () => {
        expect(lines(found, (entry) => entry.overlay)).toEqual([]);
      });

      it("gives every interactive element its target size", () => {
        expect(lines(found, (entry) => entry.target)).toEqual([]);
      });

      it("scrolls only in a Scrollable and never as a page on desktop and tablet", () => {
        expect(lines(found, (entry) => entry.scroll)).toEqual([]);
      });

      it("reaches the text contrast, and axe-core judges the same elements the same way", () => {
        expect(lines(found, (entry) => entry.contrast)).toEqual([]);
        expect(found.every((entry) => entry.axe !== null), "axe-core is a dev dependency of the root package.json: run `repo dependencies sync`").toBe(true);
        expect(found.flatMap((entry) => entry.axe ? [entry.axe.axeFailOursPass, entry.axe.axePassOursFail] : []).reduce((sum, count) => sum + count, 0)).toBe(0);
      });

      it("summarises the screens it measured", () => {
        expect(found.length).toBeGreaterThan(0);
        expect(found.filter((entry) => counts(entry) !== "").map((entry) => `${entry.screen}: ${counts(entry)}`)).toEqual([]);
      });
    });
  }

  describe(`🌐️ idiom ${vp.name}, introduction`, () => {
    it("never covers its target", async () => {
      const steps = await introduction(browser, vp, "light");
      expect(steps.length, "the introduction shows").toBeGreaterThan(0);
      expect(steps.filter((step) => step.overlap > 0).map((step) => `step ${step.step}: ${step.overlap} px2 of ${step.targets} targets`)).toEqual([]);
    }, 300_000);
  });
}

for (const vp of geometry.select.viewports) {
  for (const mode of geometry.select.modes) {
    describe(`🌐️ idiom ${vp.name}, matching selects by ${mode}`, () => {
      it("completes when every option of the heating quiz is chosen, never freezes a frame and scores", async () => {
        const result = await matchingSelects(browser, vp, mode);
        expect(result.slowestFrame, "a frame after every choice").toBeLessThan(geometry.select.frameMs);
        expect(result.slowestAction, "ms of the slowest choice").toBeLessThan(geometry.select.actionMs);
        expect(result.chosen, "selects chosen").toBeGreaterThanOrEqual(16);
        expect(result.scored, "the results show a score").toBe(true);
      }, 600_000);
    });
  }
}
