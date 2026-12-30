import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { createTransferRequestGroups } from "./startup-transfer.mjs";
const rows = JSON.parse(await readFile(new URL("./startup-request-group.cases.json", import.meta.url)));
test("same public request identity groups across targets while different versions stay separate", () => {
  const groups = createTransferRequestGroups();
  assert.deepEqual(rows.map(({path,method,search}) => groups.identify(path,method,search)), rows.map(x => x.expected));
  assert.equal(createTransferRequestGroups().identify("/any", "GET", "?v=run-local"), 1);
});
