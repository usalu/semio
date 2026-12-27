import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";
import { Kind, parse as parseGraphQl } from "graphql";
import protobuf from "protobufjs";

const schemaDirectory = process.argv[2];
assert.ok(schemaDirectory, "Pass the FEM artifact schema directory");
const sources = await Promise.all(["🔣️.json", "🔗️.graphql", "🧪️tests/🕸️mesh-state/🔣️.json"]
  .map(file => readFile(join(schemaDirectory, file), "utf8")));
const [json, graphql, cases] = sources;
const schema = JSON.parse(json!);
assert.equal(schema.properties.mesh["x-semio-state"], "artifact");
assert.ok(!schema.required.includes("mesh"));

const graphArtifact = parseGraphQl(graphql!).definitions
  .find(node => node.kind === Kind.OBJECT_TYPE_DEFINITION && node.name.value === "Fem3dArtifact");
assert.ok(graphArtifact?.kind === Kind.OBJECT_TYPE_DEFINITION);
const graphMesh = graphArtifact.fields?.find(field => field.name.value === "mesh");
assert.equal(graphMesh?.type.kind, Kind.NAMED_TYPE);
assert.equal(graphMesh?.type.kind === Kind.NAMED_TYPE ? graphMesh.type.name.value : null, "FemMeshSettings");
const state = graphMesh?.directives?.find(directive => directive.name.value === "state");
assert.ok(state?.arguments?.some(arg => arg.name.value === "class" && arg.value.kind === Kind.ENUM && arg.value.value === "ARTIFACT"));

const binarySchema = await protobuf.load(join(schemaDirectory, "🛰️.proto"));
binarySchema.resolveAll();
const binaryArtifact = binarySchema.lookupType("semio.s.fem.fem3d.artifact.Fem3dArtifact");
const mesh = binaryArtifact.fields.mesh;
assert.equal(mesh?.id, 10);
assert.equal(mesh?.type, "FemMeshSettings");
const validate = new Ajv({ strict: false }).compile(schema);
const empty = {
  nodes: [], elements: [], materials: [], sections: [], solids: [], supports: [], loadCases: [], combinations: [],
  analysis: { modalCount: 1, bucklingCount: 1, deformationScale: 1 },
};
const { sizes } = JSON.parse(cases!);
for (const size of sizes) {
  const snapshot = size === null ? empty : { ...empty, mesh: { size } };
  assert.ok(validate(snapshot), JSON.stringify(validate.errors));
  const decoded = binaryArtifact.toObject(binaryArtifact.decode(binaryArtifact.encode(binaryArtifact.fromObject(snapshot)).finish()));
  assert.equal(Object.hasOwn(decoded, "mesh"), size !== null);
  assert.equal(decoded.mesh?.size ?? null, size);
}
console.log(`Validated ${sizes.length} FEM mesh states using Ajv, GraphQL and protobufjs`);
