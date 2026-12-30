const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const Ajv = require('ajv');
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, name), 'utf8'));
const ajv = new Ajv({ allErrors: true });
const fixture = read('ink-asset-lifecycle.fixture.json');
const validateFixture = ajv.compile(read('ink-asset-lifecycle.schema.json'));
assert.ok(validateFixture(fixture), JSON.stringify(validateFixture.errors));
for (const asset of Object.values(fixture.assets)) {
  const [header, encoded] = asset.sourceDataUri.split(',');
  assert.equal(header, 'data:' + asset.mime + ';base64');
  const bytes = Buffer.from(encoded, 'base64');
  assert.equal(bytes.toString('base64'), asset.base64);
  assert.equal(bytes.toString('hex'), asset.hex);
  assert.equal(bytes.length, asset.extent);
}
const pages = fixture.cases.find(item => item.id === 'exact-binary-pages').events.filter(item => item.event === 'page');
assert.equal(Buffer.concat(pages.map(page => Buffer.from(page.hex, 'hex'))).toString('hex'), fixture.assets.binary.hex);
const validateMessage = ajv.compile(read('ink-asset-source.schema.json'));
const binding = {controllerId:'controller-a', appInstanceId:7, parentDocumentId:'document-a', revision:'4', generation:'1', assetKey:'asset-1'};
const handle = {binding, operationId:'1'};
const messages = [{kind:'open',binding,purpose:'save'},{kind:'opened',handle,mime:'application/octet-stream',extent:'8'},{kind:'read',handle,offset:'0',maximumBytes:3},{kind:'page',handle,offset:'0',dataBase64:'AAF/',terminal:false},{kind:'page',handle,offset:'8',dataBase64:'',terminal:true},{kind:'close',handle},{kind:'closed',handle}];
for (const message of messages) assert.ok(validateMessage(message), JSON.stringify(validateMessage.errors));
assert.equal(validateMessage({kind:'open',binding:{...binding,generation:'0'},purpose:'save'}), false);
console.log('Validated ' + fixture.cases.length + ' fixture cases, ' + messages.length + ' source messages, and exact bytes');
