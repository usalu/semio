import { strict as assert } from 'node:assert';
import { spawn } from 'node:child_process';
import { closeSync, openSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { createDiagnosticProxy } from './clock-same-raw-proxy.mjs';
import { verifyCoreReceipts } from './clock-same-raw.ts';
import { fileSha256, verifyLayoutPublication } from './layout-publication-proof.mjs';

const [alternateName, output] = process.argv.slice(2);
assert.match(alternateName ?? '', /^[a-z0-9-]{1,48}$/);
assert.match(output ?? '', /^[a-z0-9-]{1,35}$/);
const ticket = import.meta.dirname, root = resolve(ticket, '../../../../../../..'), generated = join(ticket, '🗑️generated');
const modules = join(root, '.cache/b/p/m/browser/prototype/modules'), layout = join(modules, '📏️layout');
const alternate = join(generated, alternateName, 'payload');
const receipt = JSON.parse(readFileSync(join(alternate, 'diagnostic.json'), 'utf8'));
const source = '/Users/ueli/.lv/o/3f08/c/1f3eafe9697b';
const rawHash = '9ca70025e71edc8e247ec949b868c8a42706896666fd9e766facda0b5455c4bc';
const workerHash = '42a9569a2699b424afc40148376f047b018f277e5c7c7514f35ea99af7ac0840';
assert.equal(receipt.diagnostic, true); assert.equal(receipt.rawHash, rawHash); assert.equal(receipt.workerHash, workerHash);
assert.equal(receipt.compilerHash, '6f9f0ec90567aea0a50dc1fab753b4649e0e6d594bf5f4b07d0d93fc2cf78caa');
const baseline = verifyLayoutPublication(layout, source, 'performance');
assert.equal(baseline.wasm, rawHash); assert.equal(baseline.clockLowering, false);
assert.deepEqual(receipt.baseline, baseline, 'publication changed since preparation');
assert.equal(fileSha256(join(modules, '🧵️shard/🟨️shard-worker.js')), workerHash);
const transpile = JSON.parse(readFileSync(join(layout, '🧾️transpile.json'), 'utf8'));
const published = JSON.parse(readFileSync(join(modules, '.r/📏️layout/receipt.json'), 'utf8'));
const actualCores = Object.fromEntries(Object.keys(receipt.cores).map(name => [name, fileSha256(join(alternate, name))]));
verifyCoreReceipts(transpile.transpile.files, published.files, actualCores);
assert.deepEqual(actualCores, receipt.cores);
const base = 'semio_hub_layout_component.js', host = '🟨️.js';
const loaderBytes = readFileSync(join(alternate, base)), hostBytes = readFileSync(join(alternate, host));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
assert.equal(hash(loaderBytes), receipt.loader); assert.equal(hash(hostBytes), receipt.host);
const route = name => encodeURI('/🔌️plugin-modules/📏️layout/' + name);
const workerRoute = encodeURI('/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js');
const proof = Object.fromEntries(Object.entries(baseline.files).map(([name, sha]) => [route(name), sha]));
proof[workerRoute] = workerHash;
const replacements = { [route(base)]: { bytes: loaderBytes, sha256: receipt.loader }, [route(host)]: { bytes: hostBytes, sha256: receipt.host } };
const repo = process.env.SEMIO_LAYOUT_REPO ?? 'repo';
const cleanEnv = { ...process.env, NODE_PATH: join(generated, 'browser-deps/node_modules'), SEMIO_LANGUAGE: 'en', SEMIO_DEV_STALE_COMPONENT_POLICY: 'serve', SEMIO_VITE_HMR: '0' };
delete cleanEnv.SEMIO_LAYOUT_BRIDGE_DIAGNOSTIC;
for (const name of ['SEMIO_CPU_PROFILE','SEMIO_CLOCK_IMPORT_COUNTS','SEMIO_EXPORT_REQUEST_ATTRIBUTION','SEMIO_EXPORT_ADMISSION_TIMING','SEMIO_PROFILE_PNG_ONLY']) delete cleanEnv[name];
function start(args, log, env = cleanEnv) {
  const fd = openSync(join(generated, log), 'wx', 0o600);
  const child = spawn(repo, args, { cwd: root, env, stdio: ['ignore', fd, fd] }); closeSync(fd);
  const done = new Promise((resolve, reject) => { child.once('error', reject); child.once('exit', (code, signal) => resolve({code,signal})); });
  return { child, done };
}
const serverLog = output + '-listener.log';
const listener = start(['tools','exec','--light','bun','--',join(ticket,'serve-existing-layout.ts')], serverLog);
let proxy, running;
const stop = child => { if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM'); };
const cancel = () => { if (running) stop(running.child); stop(listener.child); process.exitCode = 130; };
process.once('SIGINT', cancel); process.once('SIGTERM', cancel);
try {
  let upstream;
  for (let i=0; i<1800 && !upstream; i++) {
    if (listener.child.exitCode !== null || listener.child.signalCode !== null) throw Error('listener exited before readiness');
    const log = readFileSync(join(generated,serverLog),'utf8');
    upstream = log.match(/\[dev\] serving layout for agent \S+ at (http:\/\/127\.0\.0\.1:\d+)/)?.[1];
    if (!upstream) await new Promise(resolve => setTimeout(resolve,100));
  }
  assert.ok(upstream, 'listener readiness timeout');
  proxy = createDiagnosticProxy({ upstream, proof, replacements });
  await new Promise((resolve,reject) => { proxy.server.once('error',reject); proxy.server.listen(6084,'127.0.0.1',resolve); });
  const url = 'http://127.0.0.1:6084';
  const records = {};
  for (const mode of ['standard','hybrid']) {
    proxy.setMode(mode); proxy.reset();
    const page = await fetch(url + '/'); assert.equal(page.status, 200); assert.match(await page.text(), /hmr off/);
    for (const [path, expected] of Object.entries(proof)) {
      const response = await fetch(url + path, { headers: { 'cache-control': 'no-cache' } });
      assert.equal(response.status, 200, path);
      const digest = createHash('sha256'); for await (const chunk of response.body) digest.update(chunk);
      assert.equal(digest.digest('hex'), mode === 'hybrid' && replacements[path] ? replacements[path].sha256 : expected, path);
    }
    assert.deepEqual(proxy.snapshot().failures, []); proxy.reset();
    const env = { ...cleanEnv, SEMIO_PROBE_URL: url + '/?plugin=layout&example=demo', SEMIO_PROBE_OUT: output + '-' + mode, SEMIO_EXPORT_TIMING_ONLY: '1', SEMIO_PROFILE_SVG_ONLY: '1' };
    const run = running = start(['tools','exec','--light','bun','--',join(ticket,'profile-layout-exports.mjs')], output + '-' + mode + '.log', env);
    const result = await Promise.race([run.done, listener.done.then(() => { throw Error('listener exited during browser run'); })]);
    running = undefined;
    assert.equal(result.code,0,mode + ' browser failed');
    const observed = proxy.snapshot(); assert.deepEqual(observed.failures, []);
    for (const path of [route(base),route(host),workerRoute,...Object.keys(receipt.cores).map(route)]) assert.ok(observed.events.some(event => event.path === path && event.status === 200), 'browser did not load ' + path);
    const artifact = join(generated, output + '-' + mode, 'layout.svg');
    const media = JSON.parse(readFileSync(join(generated,output + '-' + mode,'svg.json'),'utf8'));
    assert.equal(media.sha256,fileSha256(artifact)); assert.equal(media.timingOnly,true);
    records[mode] = { observed, media };
  }
  const normalize = events => events.map(({path,status,upstream}) => ({path,status,upstream})).sort((a,b) => JSON.stringify(a).localeCompare(JSON.stringify(b)));
  assert.deepEqual(normalize(records.standard.observed.events),normalize(records.hybrid.observed.events),'different upstream requests or bytes');
  assert.equal(records.standard.media.sha256,records.hybrid.media.sha256,'SVG bytes differ');
  assert.deepEqual(readFileSync(join(generated,output+'-standard','layout.svg')),readFileSync(join(generated,output+'-hybrid','layout.svg')),'SVG physical bytes differ');
  writeFileSync(join(generated,output+'-comparison.json'),JSON.stringify({ diagnostic:true, upstream, workerHash, rawHash, records },null,2)+'\n',{flag:'wx',mode:0o600});
  console.log(JSON.stringify({ diagnostic:true, standardMs:records.standard.media.ms, hybridMs:records.hybrid.media.ms, svgSha256:records.standard.media.sha256 }));
} finally {
  if (running) { stop(running.child); await running.done; }
  if (proxy) await new Promise(resolve => proxy.server.close(resolve));
  stop(listener.child); await listener.done;
  process.off('SIGINT',cancel); process.off('SIGTERM',cancel);
}
