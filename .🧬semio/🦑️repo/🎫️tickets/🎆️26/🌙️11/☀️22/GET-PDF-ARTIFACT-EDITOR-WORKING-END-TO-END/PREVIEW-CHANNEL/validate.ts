/** 🧪️ Validates both preview fixture files against their schemas with Ajv: `bun validate.ts`. */
import Ajv from "ajv";
import events from "./preview.fixtures.json";
import eventSchema from "./preview.schema.json";
import pages from "./preview.page.fixtures.json";
import pageSchema from "./preview.page.schema.json";

const ajv = new Ajv({ allErrors: true });
const event = ajv.compile(eventSchema);
const page = ajv.compile(pageSchema);
let failures = page(pages) ? 0 : 1;
if (failures) console.error(page.errors);
for (const row of events.cases) {
  for (const [state, version, bytes] of row.events) {
    const value = state === "published" ? { operation: "open", version, state, schema: "stdio.pdf", bytes } : { operation: "open", version, state };
    if (!event(value)) { failures += 1; console.error(row.name, event.errors); }
  }
}
for (const bad of [{ operation: "open", version: 0, state: "failed" }, { operation: "open", version: 1, state: "replaced", bytes: "YQ==" }]) {
  if (event(bad)) { failures += 1; console.error("accepted", bad); }
}
console.log(`${events.cases.length} event cases, ${pages.cases.length} page cases, ${failures} failures`);
process.exit(failures ? 1 : 0);
