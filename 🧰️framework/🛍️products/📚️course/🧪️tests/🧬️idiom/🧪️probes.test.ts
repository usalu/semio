// @vitest-environment node
/** 🧪️ The browser audit of the Semio idiom, tested on its own: small HTML pages from `🧬️idiom.cases.json` (`probes`) that show each defect (text on a hairline, a frame in a frame, cells of one column with different widths, a gap behind a `display: contents` wrapper) and its fix, measured by the same `audit` function the dev-page sweep runs. They need Chromium but no dev server, so the audit is proven before it judges the course.
 *
 * @see ./🧬️idiom.cases.json
 * @see ./📐️audit.mjs
 */

import { afterAll, beforeAll, describe, expect, it } from "vitest";
import cases from "./🧬️idiom.cases.json";
import { audit } from "./📐️audit.mjs";
import { launch, judged, type Browser } from "./🏃️run.mjs";

let browser: Browser;
beforeAll(async () => { browser = await launch(); }, 120_000);
afterAll(async () => { await browser?.close(); });

describe("🧪️ idiom audit probes", () => {
  for (const probe of cases.probes) {
    it(probe.name, async () => {
      const page = await browser.newPage();
      await page.setContent(`<!doctype html><meta charset="utf-8"><body style="margin:0">${probe.html}</body>`);
      const result = (await page.evaluate(audit, judged)) as unknown as Record<string, number>;
      await page.close();
      const counted = Object.fromEntries(Object.keys(probe.expected).map((rule) => [rule, result[`${rule}Count`]]));
      expect(counted).toEqual(probe.expected);
    }, 60_000);
  }
});
