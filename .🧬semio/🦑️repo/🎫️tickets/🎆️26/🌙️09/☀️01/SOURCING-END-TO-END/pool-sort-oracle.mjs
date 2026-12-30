import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { orderBy } from "lodash-es";

const { rows, cases } = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const { locale, column, direction, ids } of cases) {
  test(`${locale} Pool ${column} ${direction}`, () => {
    const keys = column === "module"
      ? [row => row.module[locale], row => row.moduleId]
      : [row => row.display[locale], row => row.name];
    assert.deepEqual(orderBy(rows, keys, [direction, direction]).map(row => row.id), ids);
  });
}
