import { expect, test } from "bun:test";
import take from "lodash/take";
import uniq from "lodash/uniq";
import fixture from "../🧫️fixtures/🕘️recent-colors/🔣️.json";

test("🕘️ lodash reproduces the shared recent-colour cases", () => {
  for (const { recent, used, expected } of fixture.cases) expect(take(uniq([used.toLowerCase(), ...recent.split(" ").filter(Boolean)]), fixture.maximum).join(" ")).toBe(expected);
});
