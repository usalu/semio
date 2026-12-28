import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { Kind, parse, print } from "graphql";
import protobuf from "protobufjs";

const surfaces = {"g":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql","proto":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto","diffG":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql","diffProto":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto","mutationG":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️.graphql","mutationProto":"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛰️.proto"};
const exchange = JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json", "utf8"));
const rule = exchange.wire.kindCompatibility[0];
assert.equal(rule.id, exchange.source.compatibility[0].id);

for (const schema of [surfaces.g, surfaces.mutationG, surfaces.diffG]) {
  const definition = parse(await readFile(schema, "utf8"));
  const typeName = schema === surfaces.diffG ? "Puzzle3dKindCompatibilityPatch" : "Puzzle3dKindCompatibility";
  const type = definition.definitions.find(row => row.kind === Kind.OBJECT_TYPE_DEFINITION && row.name.value === typeName);
  assert.ok(type?.kind === Kind.OBJECT_TYPE_DEFINITION);
  const field = type.fields?.find(field => field.name.value === "id");
  assert.ok(field);
  assert.equal(print(field.type), "String");
}

for (const schema of [surfaces.proto, surfaces.mutationProto]) {
  const { root, package: namespace } = protobuf.parse(await readFile(schema, "utf8"));
  const rows = root.lookupType(namespace + ".Puzzle3dKindCompatibility");
  const representation = root.lookupType(namespace + ".Puzzle3dRepresentation");
  assert.equal(rows.decode(rows.encode(rule).finish()).id, rule.id);
  const attrs = exchange.metadataTransfer.representationAttributes;
  const decoded = representation.toObject(representation.decode(representation.encode({ attributes: attrs }).finish()));
  assert.deepEqual(decoded.attributes, attrs.map((entry: { definition: string | null }) => {
    const { definition, ...row } = entry;
    return definition === null ? row : { ...row, definition };
  }));
}

const diff = await readFile(surfaces.diffProto, "utf8");
const message = diff.match(/^message Puzzle3dKindCompatibilityPatch \{[\s\S]+?^\}/mu);
assert.ok(message);
const artifact = await readFile(surfaces.proto, "utf8");
const specificity = artifact.match(/^enum Puzzle3dCompatSpecificity \{[\s\S]+?^\}/mu);
assert.ok(specificity);
const patch = protobuf.parse('syntax = "proto3";\n' + specificity[0] + "\n" + message[0]).root.lookupType("Puzzle3dKindCompatibilityPatch");
for (const [input, presence] of [[{}, undefined], [{ id: "" }, "id"], [{ id: rule.id }, "id"], [{ clearId: {} }, "clearId"]] as const) {
  const decoded = patch.toObject(patch.decode(patch.encode(input).finish()), { oneofs: true });
  assert.equal(decoded.idChange, presence);
  if ("id" in input) assert.equal(decoded.id, input.id);
}

const mutationSchema = JSON.parse(await readFile("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📚️catalog/🤝connect-kind-compatibility/🧬️schema/🔣️.json", "utf8"));
const validate = new Ajv({ strict: false }).compile(mutationSchema);
const connect = { mutation: "connectKindCompatibility", ...rule, important: false, specificity: "vortex" };
assert.equal(validate(connect), true, JSON.stringify(validate.errors));
assert.equal(validate({ ...connect, id: 8 }), false);
console.log("GraphQL fields, Protobuf catalog round trips, sparse ID clearing and the JSON mutation schema verified");
