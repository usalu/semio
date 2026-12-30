const assert = require('node:assert/strict');
const { execFileSync, spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const Ajv = require('ajv');

const executable = path.resolve(process.argv[2]);
const work = fs.mkdtempSync(path.join(__dirname, '🗑️generated', 'mf-'));
const token = 'isolated-inventory-fixture-only';
const configured = ['fixture-live', 'fixture-stale', 'fixture-server'];
const now = Date.now();
const config = path.join(work, 'config.json');
fs.writeFileSync(config, JSON.stringify({ id: 'fixture-observer', projects: {} }));
for (const id of configured) {
  const origin = path.join(work, 'v1', 'origins', id);
  fs.mkdirSync(origin, { recursive: true });
  if (id !== 'fixture-server') {
    fs.writeFileSync(path.join(origin, 'ready.json'), JSON.stringify({
      ready: true, state: 'ready', platform: 'linux', beatMilliseconds: 60_000,
      updatedMs: id === 'fixture-stale' ? now - 900_000 : now,
    }));
  }
  if (id !== 'fixture-server') {
    fs.writeFileSync(path.join(origin,'inventory.json'), JSON.stringify({version:1,origin:id,atMs:id==='fixture-live'?now:now-950000,programs:['Tool 3.2'],accounts:['operator'],os:'Linux 6.8',
      aiAccounts:[{provider:'codex',status:'signed-in',resetCredits:0,atMs:now,limits:[{name:'primary',usedPercent:72,windowMinutes:300,resetAt:now+60000,resetAvailable:false}]}]}));
    fs.writeFileSync(path.join(origin,'accounts.json'),JSON.stringify({version:1,origin:id,atMs:now,tools:[{id:'claude-cli',installed:true,version:'2.0',signedIn:true,fingerprint:'00112233aaee',plan:'max',private:'excluded'}]}));
  }
  fs.writeFileSync(path.join(origin, 'host.json'), JSON.stringify({
    version: 1, origin: id, platform: 'darwin', atMs: id === 'fixture-server' ? now : now - 900_000,
    model: { chip: 'Fixture chip' }, cpu: { busyPercent: 28 }, memory: { totalMegabytes: 8192, availableMegabytes: 6144 },
  }));
}
const roster = path.join(work, 'v1', 'fleet', 'mesh', 'roster');
fs.mkdirSync(roster, { recursive: true });
fs.writeFileSync(path.join(roster, 'fixture-mesh.json'), JSON.stringify({
  originId: 'fixture-mesh', platform: 'win32', wallMs: now, addresses: ['192.0.2.1'],
}));
fs.writeFileSync(path.join(roster, 'fixture-mismatch.json'), JSON.stringify({ originId: 'wrong-machine' }));
const env = { ...process.env, SEMIO_DASHBOARD_DATA: path.join(work, 'data'), SEMIO_DASHBOARD_CONFIG: config,
  SEMIO_DASHBOARD_TOKEN: token, SEMIO_FLEET_STORE_ROOT: work };
const schema = JSON.parse(execFileSync(executable, ['cli', 'contract'], { env }));
const validate = new Ajv({ strict: false }).compile(schema);
const worker = spawn(executable, ['web', '127.0.0.1:0'], { env });

async function check() {
  const url = await new Promise((resolve, reject) => {
    let log = '';
    worker.stderr.on('data', chunk => {
      log += chunk.toString();
      const address = log.match(/http:\/\/127\.0\.0\.1:\d+(?=\s)/u);
      if (address) resolve(address[0]);
    });
    worker.once('exit', code => reject(new Error(`Worker exited with ${code}`)));
    worker.once('error', reject);
    const deadline = setTimeout(() => reject(new Error('Worker did not start within 60 seconds')), 60_000);
    worker.once('close', () => clearTimeout(deadline));
  });
  let state;
  for (let attempt = 0; attempt < 60; attempt++) {
    const response = await fetch(`${url}/api/state`, { headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(5000) });
    state = await response.json();
    if (state.nodes.some(row => row.id === 'fixture-live')) break;
    await new Promise(resolve => setTimeout(resolve, 250));
  }
  assert(validate(state), JSON.stringify(validate.errors));
  const byOrigin = new Map(state.nodes.map(node => [node.origin, node]));
  for (const id of configured) assert.equal(byOrigin.get(id)?.controllable, false, id);
  const live=byOrigin.get('fixture-live');
  assert(live.programs.includes('Tool 3.2'));
  assert(live.programs.includes('claude-cli 2.0'));
  assert.deepEqual(live.accounts,['operator']);
  assert.equal(live.aiAccounts.find(a=>a.provider==='codex').limits[0].resetAvailable,false);
  assert.equal(live.aiAccounts.find(a=>a.provider==='claude').account,'00112233aaee');
  assert(!JSON.stringify(live).includes('excluded'));
  assert.equal(byOrigin.get('fixture-stale').inventoryAt,now-950000);
  assert.equal(byOrigin.get('fixture-live').online, true);
  assert.equal(byOrigin.get('fixture-live').at, now);
  assert.equal(byOrigin.get('fixture-live').cpu, null);
  assert.equal(byOrigin.get('fixture-stale').online, false);
  assert.match(byOrigin.get('fixture-stale').error, /stale/u);
  assert.equal(byOrigin.get('fixture-server').online, true);
  assert.equal(byOrigin.get('fixture-server').os, 'darwin');
  assert.equal(byOrigin.get('fixture-server').cpu, 28);
  assert.equal(byOrigin.get('fixture-server').memory, 25);
  assert.equal(byOrigin.get('fixture-server').hardware, 'Fixture chip');
  assert.equal(byOrigin.get('fixture-mesh').online, false);
  assert.equal(byOrigin.get('fixture-mesh').platform, 'win32');
  assert(!('addresses' in byOrigin.get('fixture-mesh')));
  assert(!byOrigin.has('fixture-mismatch'));
  const catalogServer = byOrigin.get('g1-server');
  assert(catalogServer?.hardware);
  const catalogOnly = state.nodes.find(node => node.source === 'fleet-registry' && node.hardware);
  assert(catalogOnly);
  assert.equal(catalogOnly.online, false);
  assert.equal(catalogOnly.at, 0);
  assert(!('ipv4' in catalogServer));
  console.log('PASS wire schema, host telemetry, readiness fallback, mesh-only membership, and catalog metadata');
}

check().catch(error => { console.error(error); process.exitCode = 1; }).finally(() => worker.kill());
worker.once('exit', () => fs.rmSync(work, { recursive: true, force: true }));
