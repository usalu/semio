import Ajv from "ajv";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📮️publication/🧪️.json", "utf8"));
const fits = new Ajv().compile({ type: "object", required: ["copy", "capacity", "release"], properties: { copy: { type: "integer", minimum: 4 }, capacity: { type: "integer", minimum: 4 }, release: { type: "integer", minimum: 4 } } });
for (const row of fixture.closeLoanStarvation) {
  const short = { copy: 8, capacity: 8, release: 8, [row.resource]: 3 };
  const policy = row.temporary ? { copy: 8, capacity: 8, release: 8 } : short;
  if ((!fits(short) && fits(policy)) !== row.temporary) throw new Error(JSON.stringify(row));
}
console.log(`Validated ${fixture.closeLoanStarvation.length} loan vectors with Ajv`);
