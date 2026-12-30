const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const Ajv = require('ajv');
const { createMachine, createActor, assign } = require('xstate');
const parseDataUrl = require('data-urls');
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, name), 'utf8'));
const fixture = read('ink-asset-custody.fixture.json');
const ajv = new Ajv({ allErrors: true });
const validate = ajv.compile(read('ink-asset-custody.schema.json'));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const ingress = ajv.compile(read('ink-asset-inventory-ingress.schema.json'));
const canonicalU64 = value => /^(0|[1-9][0-9]*)$/.test(value) && BigInt(value) <= 18446744073709551615n;
const owners = fixture.owners;
for (const owner of Object.values(owners)) {
  assert.ok(['revision','generation','surfaceGeneration','componentGeneration'].every(key => canonicalU64(owner[key])));
  assert.ok(BigInt(owner.generation) > 0n);
}
const ownerEquals = (a, b) => ['plugin','controller','instance','document','revision','generation','assetKey','window','surfaceGeneration','sceneKey','sceneHost','componentGeneration'].every(key => a?.[key] === b?.[key]);
assert.equal(canonicalU64('18446744073709551615'), true);
assert.equal(canonicalU64('18446744073709551616'), false);
assert.notEqual(owners.original.generation, owners.remounted.generation);
assert.equal(Number(owners.original.generation), Number(owners.remounted.generation));
const wireOwner = { pluginId:'note-plugin', controllerId:'note', appInstanceId:7, parentDocumentId:'doc-a', revision:'4', mountGeneration:owners.original.generation, assetKey:'asset-1', windowId:'note-window', surfaceGeneration:'18', sceneNodeKey:'note-canvas', sceneHostId:'host-1', componentGeneration:'4' };
const handle = { owner: wireOwner, operation: '11', receipt: '11'.repeat(32) };
for (const item of [
  { kind: 'open', owner: wireOwner, operation: '11', receipt: handle.receipt, purpose: 'save', maximumBytes:'8' },
  { kind: 'opened', handle, mime: 'application/octet-stream', decodedExtent: '8' },
  { kind: 'read', handle, offset: '0', maximumBytes: 65536 },
  { kind: 'page', handle, offset: '6', bytesBase64: 'CgA=', terminal: true },
  { kind: 'cancel', handle }, { kind: 'acknowledge', handle }, { kind: 'closed', handle },
]) assert.ok(ingress(item), JSON.stringify(ingress.errors));
assert.ok(ingress({kind:'opened', handle, mime:'', decodedExtent:'1'}));
assert.ok(ingress({kind:'open', owner:{...wireOwner, parentDocumentId:null}, operation:'11', receipt:handle.receipt, purpose:'save', maximumBytes:'8'}));
assert.equal(ingress({kind:'read', handle, offset:'0', maximumBytes:65537}), false);
assert.equal(ingress({kind:'open', owner:{...wireOwner, mountGeneration:'0'}, operation:'11', receipt:handle.receipt, purpose:'save'}), false);
for (const test of fixture.dataUris) {
  const comma = test.uri.indexOf(',');
  const header = test.uri.startsWith('data:') && comma >= 0 ? test.uri.slice(5, comma) : null;
  const payload = header === null ? null : test.uri.slice(comma + 1);
  const encoded = header !== null && header.split(';').slice(1).some(part => part.toLowerCase() === 'base64');
  const strict = payload !== null && (!encoded || (/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(payload) && Buffer.from(payload, 'base64').toString('base64') === payload));
  assert.equal(strict, test.accepted, test.id);
  if (strict) {
    const parsed = parseDataUrl(test.uri);
    assert.ok(parsed, test.id);
    assert.equal(Buffer.from(parsed.body).toString('hex'), test.hex, test.id);
  }
}
const sameHandle = (context, event) => ownerEquals(context.owner, owners[event.owner]) && context.operation === event.operation && context.receipt === event.receipt;
const validPage = (context, event) => {
  if (!sameHandle(context, event) || !context.pending || !canonicalU64(event.offset) || BigInt(event.offset) !== context.offset) return false;
  const bytes = Buffer.from(event.hex, 'hex');
  const end = context.offset + BigInt(bytes.length);
  return bytes.length <= context.pending && end <= context.extent && (bytes.length > 0 || event.terminal) && (!event.terminal || end === context.extent);
};
const closeFailure = assign({ outcome: 'failed' });
const cancel = assign({ outcome: 'cancelled' });
const machine = createMachine({
  initial: 'idle',
  context: ({input}) => ({ authority: owners[input.authority || 'original'], owner: null, operation: null, receipt: null, maximumBytes: 0n, extent: 0n, offset: 0n, pending: 0, staged: '', committedHex: null, destinationHex: fixture.destinationBeforeHex, sourceClosed: false, tempRemaining: false, peakBytes: 0, outcome: null }),
  states: {
    idle: { on: { BEGIN: [
      { guard: ({context,event}) => ownerEquals({...context.authority, assetKey: owners[event.owner]?.assetKey}, owners[event.owner]) && Boolean(fixture.assets[owners[event.owner]?.assetKey]) && canonicalU64(event.operation) && BigInt(event.operation) > 0n && canonicalU64(event.maximumBytes), target: 'opening', actions: assign(({event}) => ({owner: owners[event.owner], operation: event.operation, receipt: event.receipt, maximumBytes: BigInt(event.maximumBytes)})) },
      { target: 'closed', actions: assign({outcome:'rejected'}) },
    ] } },
    opening: { on: { OPENED: [
      { guard: ({context,event}) => sameHandle(context,event) && canonicalU64(event.extent) && BigInt(event.extent) <= context.maximumBytes && BigInt(event.extent) === BigInt(Buffer.from(fixture.assets[context.owner.assetKey].hex, 'hex').length), target:'reading', actions:assign(({event}) => ({extent:BigInt(event.extent),tempRemaining:true})) },
      { target:'closing', actions:closeFailure },
    ], CANCEL:{guard:({context,event}) => sameHandle(context,event),target:'closing',actions:cancel}, REPLACE:{target:'closing',actions:cancel} } },
    reading: { on: {
      READ: [
        { guard:({context,event}) => sameHandle(context,event) && !context.pending && canonicalU64(event.offset) && BigInt(event.offset) === context.offset && event.max >= 1 && event.max <= fixture.maxPageBytes, actions:assign(({event}) => ({pending:event.max})) },
        { guard:({context,event}) => !sameHandle(context,event) },
        { target:'closing',actions:closeFailure },
      ],
      PAGE: [
        { guard:({context,event}) => validPage(context,event) && event.terminal, target:'ready', actions:assign(({context,event}) => ({pending:0,offset:context.offset+BigInt(Buffer.from(event.hex,'hex').length),staged:context.staged+event.hex,peakBytes:Math.max(context.peakBytes,Buffer.from(event.hex,'hex').length)})) },
        { guard:({context,event}) => validPage(context,event), actions:assign(({context,event}) => ({pending:0,offset:context.offset+BigInt(Buffer.from(event.hex,'hex').length),staged:context.staged+event.hex,peakBytes:Math.max(context.peakBytes,Buffer.from(event.hex,'hex').length)})) },
        { target:'closing',actions:closeFailure },
      ],
      CANCEL:{guard:({context,event}) => sameHandle(context,event),target:'closing',actions:cancel}, REPLACE:{target:'closing',actions:cancel},
    } },
    ready: { on: { PREPARE:{guard:({context,event}) => sameHandle(context,event),target:'prepared'}, CANCEL:{guard:({context,event}) => sameHandle(context,event),target:'closing',actions:cancel}, REPLACE:{target:'closing',actions:cancel} } },
    prepared: { on: { COMMIT:[
      {guard:({context,event}) => sameHandle(context,event),target:'closing',actions:assign(({context}) => ({outcome:'delivered',committedHex:context.staged,destinationHex:context.staged,tempRemaining:false}))},
      {},
    ], CANCEL:{guard:({context,event}) => sameHandle(context,event),target:'closing',actions:cancel}, REPLACE:{target:'closing',actions:cancel} } },
    closing: { on: { CLOSE_ACK:{guard:({context,event}) => sameHandle(context,event),target:'closed',actions:assign(({context,event}) => ({sourceClosed:true,tempRemaining:event.cleanupOk === false && context.tempRemaining,outcome:event.cleanupOk === false && context.tempRemaining ? 'cleanup-failed' : context.outcome}))} } },
    closed: {},
  },
});
for (const test of fixture.cases) {
  const actor = createActor(machine, {input: {authority:test.authority}}).start();
  for (const event of test.events) actor.send(event);
  const snapshot = actor.getSnapshot();
  assert.equal(snapshot.value, 'closed', test.id);
  const {outcome,committedHex,sourceClosed,tempRemaining,peakBytes,destinationHex} = snapshot.context;
  assert.deepEqual({outcome,committedHex,sourceClosed,tempRemaining,peakBytes,destinationHex},test.expect,test.id);
  assert.ok(peakBytes <= fixture.maxPageBytes,test.id);
  if (outcome === 'delivered') assert.equal(committedHex, fixture.assets[snapshot.context.owner.assetKey].hex, test.id);
  actor.stop();
}
console.log('Validated ingress and ' + fixture.cases.length + ' custody traces and ' + fixture.dataUris.length + ' data-URI cases with exact u64 identities and bounded pages');
