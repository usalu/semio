import { expect, test } from "bun:test";
import get from "lodash/get";
import fixture from "../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/🧪️tests/🔣️committed-image.json";

test("picker target identifies the issuing page in its original snapshot", () => {
  const pages = [{ id: "page-1" }, { id: "page-picked" }];
  for (const row of fixture.pickerTargets) {
    const page = row.target.slice(1).some(Boolean) ? null : get(pages, [row.target[0] - 1, "id"], null);
    expect(page).toBe(row.page);
  }
});
