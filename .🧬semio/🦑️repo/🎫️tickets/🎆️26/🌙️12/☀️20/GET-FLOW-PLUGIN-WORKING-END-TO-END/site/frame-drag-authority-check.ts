import { readFileSync } from "node:fs";
import Ajv from "ajv";

const read = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const validate = new Ajv({ strict: true, allErrors: true }).compile(read("frame-drag-authority.schema.json"));
const fixture = read("frame-drag-authority.cases.json");
if (!validate(fixture)) throw new Error(JSON.stringify(validate.errors));
for (const row of fixture.cases) {
  let members = [...row.initial].sort(), checked = false, split = "", atomic = "";
  const unchanged = () => members.includes("frame") && JSON.stringify(members) === JSON.stringify([...row.initial].sort());
  for (const event of row.events) {
    if (event === "check") checked = unchanged();
    if (event === "remove-node") members = members.filter((id: string) => id !== "node");
    if (event === "delete-frame") members = [];
    if (event === "commit") {
      split = checked ? "commit" : "refuse";
      atomic = unchanged() ? "commit" : "refuse";
    }
  }
  if (split !== row.expected.split || atomic !== row.expected.atomic) throw new Error(row.id);
}
if (validate({ ...fixture, extra: true })) throw new Error("Schema accepted an unknown field");
console.log(`Ajv and interleaving model passed: ${fixture.cases.length} cases`);
