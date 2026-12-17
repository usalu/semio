import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./census-publication-cases.json" with {type:"json"};
import { awaitCatalogPublication, catalogNotifications } from "./census-publication.mjs";

for (const row of cases) test(row.name, async () => {
  const notifications = catalogNotifications();
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT value AS accepted FROM json_each(?1) WHERE value = 'verified'").get(JSON.stringify(row.observations));
    expect(oracle?.accepted ?? null).toBe(row.expected);
  } finally { db.close(); }
  let observed = 0;
  const publication = awaitCatalogPublication(notifications, row.expected === null && !row.terminal ? 15 : 1000, async () => {
    const result = row.observations[observed++];
    if (row.terminal) queueMicrotask(() => notifications.failed(row.terminal));
    if (result === "verified") return {value: result};
    if (result === "pending") return new Promise(() => {});
    if (observed < row.observations.length) notifications.changed();
    return {waiting: result};
  });
  if (row.expected === null) await expect(publication).rejects.toThrow(row.diagnostic);
  else expect(await publication).toBe(row.expected);
  expect(observed).toBe(row.observations.length);
});
