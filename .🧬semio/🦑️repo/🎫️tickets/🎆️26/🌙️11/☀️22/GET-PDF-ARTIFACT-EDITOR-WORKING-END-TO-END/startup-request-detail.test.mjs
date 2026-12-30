import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {startupRequestDetail} from './startup-request-detail.mjs';
import {createHash} from 'node:crypto';
import {mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {publishStartupTerminal, validStartup} from './startup-detail-evidence.mjs';

const parent = '/🔌️plugin-modules/🗄️stdio/🔣️.json';
const owner = '/🔌️plugin-modules/📘️stdio-pdf/';
const component = owner + 'semio_hub_stdio_pdf_1_7_editor_prototype_component';
const row = (method,resourceGroup,path,wireBytes) => ({
  method, resourceGroup, path: encodeURI(path), wireBytes,
  startMs: 1, durationMs: 2, cacheKind: 'network', done: 'complete',
  cached: false, target: 'worker', status: 200,
});

function capture(methods) {
  const routes = methods.map(method => row(method, 1, parent, 100));
  routes.push(row('GET', 2, owner + '🌉️bridge.js', 20), row('GET', 3, component + '.js', 30),
    row('GET', 4, component + '.core.wasm.gz.bin', 300));
  const wireBytes = routes.reduce((bytes, entry) => bytes + entry.wireBytes, 0);
  return {routes, dropped: 0, errors: [], workerLanes: 1, totals: {wireBytes, workerWireBytes: wireBytes}};
}

function report(methods) {
  const boot = capture(methods), opened = capture(methods);
  const evidence = {
    fixture: {bytes: 123, sha256: '1'.repeat(64)}, bootMs: 10, openedMs: 20,
    boot, opened, bootDetail: startupRequestDetail(boot), openedDetail: startupRequestDetail(opened),
    splitOwner: {pass: true}, faults: [],
  };
  return [{step: 'Cold startup and first PDF open recorded', pass: true, evidence}];
}

test('groups same descriptor across methods without query values and sums core', () => {
  const observed = capture(['HEAD', 'GET']);
  const detail = startupRequestDetail(observed);
  assert.equal(detail.totals.core, 300);
  assert.deepEqual(detail.descriptorPairs[0].methods, ['HEAD','GET']);
  assert.throws(() => startupRequestDetail({routes: [{...observed.routes[0], path: '/x?secret=1'}]}));
  assert.throws(() => startupRequestDetail({routes: [{...observed.routes[0], wireBytes: NaN}]}));
});

const observationCases = JSON.parse(readFileSync(new URL('./startup-detail-cases.json', import.meta.url))).cases;
for (const fixture of observationCases) test(fixture.id, () => {
  const value = report(fixture.methods), {openedDetail} = value[0].evidence;
  assert.equal(openedDetail.descriptorPairs.length, fixture.pairs);
  if (fixture.reportedPairs === 0) openedDetail.descriptorPairs = [];
  if (fixture.reportedPairs === 1) openedDetail.descriptorPairs = [
    {resourceGroup: 1, path: parent, methods: ['HEAD', 'GET']},
  ];
  assert.equal(validStartup(value), fixture.valid);
});

test('rejects a forged split owner even when reported grouping and wire bytes agree', () => {
  const value = report(['GET']), evidence = value[0].evidence;
  const removed = evidence.opened.routes.pop();
  evidence.opened.totals.workerWireBytes -= removed.wireBytes;
  evidence.opened.totals.wireBytes -= removed.wireBytes;
  evidence.openedDetail = startupRequestDetail(evidence.opened);
  assert.equal(validStartup(value), false);
});

test('rejects a forged worker total even when the expected owner is present', () => {
  const value = report(['GET']);
  value[0].evidence.opened.totals.workerWireBytes++;
  assert.equal(validStartup(value), false);
});

test('publishes the measured pair counts and verifies the unchanged site and exact opened fixture', async () => {
  const generated = fileURLToPath(new URL('./🗑️generated/', import.meta.url));
  await mkdir(generated, {recursive: true});
  const directory = await mkdtemp(join(generated, 'startup-terminal-'));
  const priorFixture = process.env.STARTUP_FIXTURE_PATH;
  try {
    const bytes = Buffer.from('exact startup fixture');
    const fixture = join(directory, 'fixture.pdf');
    process.env.STARTUP_FIXTURE_PATH = fixture;
    await writeFile(fixture, bytes);
    const expected = {sha256: '1'.repeat(64), captureSha256: '2'.repeat(64)};
    const fixtureSha256 = createHash('sha256').update(bytes).digest('hex');
    const runs = [
      {id: 'without-head', methods: ['GET'], count: 0, pass: true},
      {id: 'with-head', methods: ['HEAD','GET'], count: 1, pass: true},
      {id: 'changed-site', methods: ['GET'], count: 0, changed: true, pass: false},
      {id: 'changed-file', methods: ['GET'], count: 0, wrongFixture: true, pass: false},
    ];
    for (const run of runs) {
      const output = join(directory, run.id);
      await mkdir(join(output, 'browser'), {recursive: true});
      const value = report(run.methods);
      value[0].evidence.fixture = {bytes: bytes.length, sha256: run.wrongFixture ? '3'.repeat(64) : fixtureSha256};
      await writeFile(join(output, 'browser', 'journey.json'), JSON.stringify(value));
      const verify = async () => run.changed ? {...expected, captureSha256: '4'.repeat(64)} : expected;
      const terminal = await publishStartupTerminal({output, site: directory, code: 0, expected, verify});
      assert.equal(terminal.pass, run.pass, run.id);
      if (!run.wrongFixture) assert.deepEqual(terminal.evidence.descriptorPairs, {boot: run.count, opened: run.count});
      assert.deepEqual(JSON.parse(await readFile(join(output, 'terminal.json'), 'utf8')), terminal);
      await assert.rejects(publishStartupTerminal({output, site: directory, code: 0, expected, verify}), {code: 'EEXIST'});
    }
  } finally {
    if (priorFixture === undefined) delete process.env.STARTUP_FIXTURE_PATH;
    else process.env.STARTUP_FIXTURE_PATH = priorFixture;
    await rm(directory, {recursive: true});
  }
});
