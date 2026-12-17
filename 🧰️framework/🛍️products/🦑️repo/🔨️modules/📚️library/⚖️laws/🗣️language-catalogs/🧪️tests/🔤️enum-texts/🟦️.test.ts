import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { enumTextPairsV1 } from "../../🔤️enum-texts/🟦️.ts";

const framework = resolve(import.meta.dir, "../../../../../../../../");

/** 🔤️ Every value of a closed set that a catalog renders under a key family has its text in both languages (a catalog admits only leaves that carry both), found from the schemas and the catalogs alone.
 * @see ../../🔤️enum-texts/🟦️.ts */
test("every rendered enum value has a text in its catalogue", () => {
  const pairs = enumTextPairsV1(framework);
  expect(pairs.length, "the scanner finds the rendered enums").toBeGreaterThanOrEqual(8);
  expect(pairs.filter((pair) => pair.missing.length > 0).map((pair) => `${pair.catalog} ${pair.family}.<value> misses ${pair.missing.join(",")} of ${pair.enumFile}${pair.enumPath}`)).toEqual([]);
}, 120000);
