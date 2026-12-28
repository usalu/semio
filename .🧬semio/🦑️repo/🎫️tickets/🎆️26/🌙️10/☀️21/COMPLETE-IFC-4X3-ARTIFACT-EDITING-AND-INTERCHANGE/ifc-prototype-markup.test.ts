import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { missingPrototypeIds } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/markup.ts";

test("the proof build refuses a missing declared editor control", async () => {
  const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/";
  const [app, page] = await Promise.all(["app.ts", "index.html"].map(name => readFile(root + name, "utf8")));
  expect(missingPrototypeIds(app!, page!)).toEqual([]);
  expect(missingPrototypeIds(app!, page!.replace('id="create-property-type"', 'id="unbound-property-type"'))).toEqual(["create-property-type"]);
});
