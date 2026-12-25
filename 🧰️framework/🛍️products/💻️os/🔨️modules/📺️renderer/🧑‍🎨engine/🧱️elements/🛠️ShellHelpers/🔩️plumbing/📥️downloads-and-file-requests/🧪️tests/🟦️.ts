/** 🧪️ Files offered to the next selection ({@link ../🧫️fixtures/🔣️.json}) are taken once, and never after the offer is withdrawn. */
import assert from "node:assert/strict";
import { test } from "node:test";

import fixtures from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { offerSelectedFilesV1, requestFileSelectionV1 } from "../🟦️.ts";

for (const row of fixtures.offers) {
  test(row.name, async () => {
    const withdraw = offerSelectedFilesV1(row.files.map((name) => new File([name], name)));
    if (row.withdrawn) withdraw();
    assert.deepEqual((await requestFileSelectionV1("", row.multiple)).map((file) => file.name), row.selected);
    assert.deepEqual(await requestFileSelectionV1("", row.multiple), []);
  });
}
