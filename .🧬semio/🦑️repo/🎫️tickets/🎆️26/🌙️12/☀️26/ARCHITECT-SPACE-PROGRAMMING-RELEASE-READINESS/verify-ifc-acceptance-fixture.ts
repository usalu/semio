/** 🏗️ Checks the IFC browser journey against its authored STEP samples and existing contract witnesses. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const play = "🏢️semio-tech/🎡️play";
const ifc = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc";
const fixtures = `${play}/🧪️tests/🎭️acceptance/🧫️fixtures`;
const readJson = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const nonempty = { type: "string", minLength: 1 };
const id = { type: "integer", minimum: 1 };
const object = (properties: Record<string, unknown>) => ({
  type: "object", properties, additionalProperties: false, required: Object.keys(properties),
});
const schema = object({
  variant: nonempty, dialect: nonempty, sample: nonempty,
  wall: object({ field: nonempty, entityId: id, shapeId: id, originalName: nonempty, editedName: nonempty, record: nonempty }),
  otherEditions: {
    type: "array", minItems: 2, maxItems: 2, uniqueItems: true,
    items: object({ dialect: nonempty, sample: nonempty, schema: { enum: ["IFC2X3", "IFC4"] }, nameField: nonempty, originalName: nonempty, editedName: nonempty }),
  },
});
const validate = new Ajv().compile(schema);
const workflow = readJson(`${fixtures}/🏗️ifc/🔣️.json`);
assert.ok(validate(workflow), JSON.stringify(validate.errors));

const routes = readJson(`${play}/🔨️modules/🧩️runtime/🔣️.json`).groups.flatMap((group: { panes: { variant: string; label: string }[] }) => group.panes);
assert.equal(routes.find((pane: { variant: string }) => pane.variant === workflow.variant)?.label, "IFC 4.3");
const registrations = readJson(`${ifc}/🧩️composition/🔣️.json`).playgrounds;
assert.equal(registrations.find((entry: { variant: string }) => entry.variant === workflow.variant)?.app, workflow.dialect);
for (const { dialect } of workflow.otherEditions) assert.ok(registrations.some((entry: { app: string }) => entry.app === dialect), dialect);
const selection = readJson(`${ifc}/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/selection-cases.json`);
const { wall } = workflow;
assert.equal(wall.entityId, selection.entityId);
assert.equal(wall.shapeId, selection.forward.at(-1));
assert.equal(wall.field, selection.selectedEdit.path);
assert.equal(wall.originalName, selection.name);
assert.equal(wall.editedName, selection.selectedEdit.value);
const step = readFileSync(workflow.sample);
assert.equal(createHash("sha256").update(step).digest("hex"), readJson(`${fixtures}/🏗️ifc4x3/🔣️.json`).sourceSha256);
const records = step.toString().split(/\r?\n/u);
assert.ok(records.some(line => line.startsWith(wall.record) && line.includes(`'${wall.originalName}'`) && line.includes(`,#${wall.shapeId},`)));
assert.ok(records.some(line => line.startsWith(`#${wall.shapeId}=IFCPRODUCTDEFINITIONSHAPE(`)));
assert.deepEqual(new Set(workflow.otherEditions.map((edition: { schema: string }) => edition.schema)), new Set(["IFC2X3", "IFC4"]));
for (const edition of workflow.otherEditions) {
  const source = readFileSync(edition.sample, "utf8");
  assert.equal(/\bFILE_SCHEMA\s*\(\s*\(\s*'([^']+)'/u.exec(source)?.[1], edition.schema);
  assert.equal(/\bFILE_NAME\s*\(\s*'([^']+)'/u.exec(source)?.[1], edition.originalName);
  assert.equal(edition.nameField, "/header/fileName/0/value");
  assert.notEqual(edition.originalName, edition.editedName);
}
console.log("IFC journey matches the Play route, shipped dialects, STEP samples, wall mesh and selection contracts.");
