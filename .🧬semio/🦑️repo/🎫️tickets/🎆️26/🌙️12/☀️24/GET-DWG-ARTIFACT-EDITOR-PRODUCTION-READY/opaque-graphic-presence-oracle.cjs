const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const protobuf = require('protobufjs');
const Ajv = require('ajv');
const { parse, print } = require('graphql');
const { Database } = require('bun:sqlite');
const artifactRoot = path.resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any');
const fixture = JSON.parse(fs.readFileSync(path.join(artifactRoot, '🚪️io/📥️import/🧱️records/📐️entities/proxy-boundaries.json'), 'utf8'));
const schemaRoot = path.join(artifactRoot, '🧬️schema');
const readSchema = (folder, filename) => fs.readFileSync(path.join(schemaRoot, folder, filename), 'utf8');
const schema = JSON.parse(readSchema('', '🔣️.json'));
const ajv = new Ajv({ strict: false }).addSchema(schema);
const validate = ajv.compile({ $ref: `${schema.$id}#/definitions/opaqueEntity` });
const messages = [['', 'artifact'], ['📸️snapshot', 'snapshot'], ['🔺️diff', 'diff']].map(([folder, name]) => {
  const graphql = parse(readSchema(folder, '🔗️.graphql'));
  const opaque = graphql.definitions.find(definition => definition.name?.value === 'DwgOpaqueEntity');
  const field = opaque.fields.find(field => field.name.value === 'graphic');
  assert.equal(print(field.type), '[Int!]', `${name} GraphQL graphic allows absent graphics`);
  const message = protobuf.parse(readSchema(folder, '🛰️.proto')).root.lookupType(`semio.s_stdio_dwg.${name}.DwgOpaqueEntity`);
  assert.equal(message.fields.graphic.options?.proto3_optional, true, `${name} has protobuf field presence`);
  return message;
});
const common = {
  mode: 'modelSpace', color: { kind: 'byLayer', index: 256, rgb: 0 }, linetypeScale: 1,
  linetype: 'byLayer', plotStyle: 'byLayer', material: 'byLayer', shadow: 0,
  invisible: 0, lineweight: 29, layerHandle: 16,
};
const record = { reason: 'unknownClass', detail: 'proxy', verbatim: false, ...fixture.sharedRecord };
const database = new Database(':memory:');
database.run('CREATE TABLE entity(document TEXT NOT NULL CHECK(json_valid(document)))');
const insert = database.query('INSERT INTO entity(document) VALUES (?)');
const read = database.query("SELECT json_type(document,'$.graphic') AS kind, json_array_length(document,'$.graphic') AS length, document FROM entity WHERE rowid=?");
for (const [index, item] of fixture.cases.filter(item => item.result === 'accept').entries()) {
  const graphic = item.graphic === null ? {} : { graphic: Uint8Array.from(item.graphic) };
  for (const message of messages) {
    const wire = message.encode(message.create(graphic)).finish();
    assert.equal(Buffer.from(wire).toString('hex'), item.protoHex, item.id);
    const decoded = message.decode(wire);
    assert.equal(Object.hasOwn(decoded, 'graphic'), item.graphic !== null, item.id);
    if (item.graphic !== null) assert.deepEqual(Array.from(decoded.graphic), item.graphic, item.id);
  }
  const canonical = { common, record, ...(item.graphic === null ? {} : { graphic: item.graphic }) };
  assert.equal(validate(canonical), true, `${item.id}: ${ajv.errorsText(validate.errors)}`);
  const document = { ...(item.graphic === null ? {} : { graphic: item.graphic }), record: fixture.sharedRecord };
  insert.run(JSON.stringify(document));
  const row = read.get(index + 1);
  assert.equal(row.kind, item.graphic === null ? null : 'array', item.id);
  assert.equal(row.length, item.graphic === null ? null : item.graphic.length, item.id);
  assert.deepEqual(JSON.parse(row.document), document, item.id);
  const bits = item.graphic === null ? '0' : '1' + (item.graphic.length ? '001' + item.graphic.length.toString(2).padStart(8, '0') : '000') + item.graphic.map(byte => byte.toString(2).padStart(8, '0')).join('');
  assert.equal(bits, item.bits.slice(0, item.mainEnd), item.id);
}
for (const graphic of [null, [-1], [256], [0.5], ['0']]) {
  assert.equal(validate({ common, record, graphic }), false, JSON.stringify(graphic));
}
console.log('DWG JSON, GraphQL and protobuf contracts, SQLite presence and AC1024 reference bits: 3 cases passed');
