import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
describe("column", () => {
  it("says in its title that it needs the extension", () => {
    expect(readFileSync(join(here, "../../../../🖼️assets/🏛️column/🗣️.dsl.semio"), "utf8")).toContain('title="Made-to-order column (needs the building component extension)"');
  });
});
