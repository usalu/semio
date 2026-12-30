import { expect, test } from "bun:test";
import { concat } from "lodash";
import rows from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧫️package-part-names.json";

test("the worksheet allocation inventory indexes XML and binary paths in order", () => {
  for (const { xml, binary, paths } of rows) expect(concat(xml, binary)).toEqual(paths);
});
