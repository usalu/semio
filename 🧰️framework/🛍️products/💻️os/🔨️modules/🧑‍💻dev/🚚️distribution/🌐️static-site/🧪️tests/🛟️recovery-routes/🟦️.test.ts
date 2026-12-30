/** 🛟️ The website keeps no earlier copies: the shell's load reports are acknowledged and nothing is ever set aside, never the document's bytes. */
import { expect, test } from "bun:test";
import { installStaticRoutesV1 } from "../../🛰️routes/🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json" with { type: "json" };

const scope = { location: new URL("https://site.test/"), fetch: (async () => new Response("network", { status: 599 })) as typeof fetch };
installStaticRoutesV1({ version: 1, files: [], entries: [] }, scope as never);

for (const row of rows) {
  test(`${row.method} ${row.route}`, async () => {
    const reply = await scope.fetch(`/semio-backbone/${row.route}?uri=folder%3A%2F%2Fwork&documentId=one`, { method: row.method });
    expect(reply.status).toBe(row.status);
    if (row.body) expect(await reply.json()).toEqual(row.body);
  });
}
