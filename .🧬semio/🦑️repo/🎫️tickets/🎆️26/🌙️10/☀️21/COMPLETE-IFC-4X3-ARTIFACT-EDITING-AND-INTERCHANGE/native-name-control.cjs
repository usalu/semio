const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawn } = require('node:child_process');

const root = process.cwd();
const ticket = path.relative(root, __dirname);
const generated = path.join(ticket, '🗑️generated');
const ifc = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc';
const editor = `${ifc}/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor`;
const lock = `${ifc}/Cargo.lock`;
const pins = new Map([
  [lock, '5a7428353cee46665c6d2181892218c865e22e74d34b88e588aa79378fd27061'],
  [`${editor}/name-cas.rs`, '738559c8ecd721f2c55f7dbb3fefef77791e082544c1bd4dea5a693d3e29086d'],
  [`${editor}/name-stage-owner.rs`, '7fca49dd63e1692396d0ccb18bf50795302efc00364398e91cc400b458b710a8'],
  [`${editor}/name-stage-body.rs`, '086bb6faf67fbdbd04e18c1a2c99da7f2d3ec33580f7e55f47083e37abbfaa2e'],
]);
const previous = JSON.parse(fs.readFileSync(path.join(generated, 'cargo-retained-after.json')));
const dependencies = JSON.parse(fs.readFileSync(path.join(generated, 'cargo-dispatch-dependencies-before.json')));
const extra = JSON.parse(fs.readFileSync(path.join(ticket, 'native-selection-generation-pins.json')));
const paths = [...new Set([...previous.rows.map(x => x.path), ...dependencies.map(x => x.path), ...Object.keys(extra), ...pins.keys()])].sort();
const sha = bytes => crypto.createHash('sha256').update(bytes).digest('hex');
const read = () => paths.map(p => ({ path: p, sha256: sha(fs.readFileSync(path.join(root, p))) }));
const before = read();
for (const row of before) if (pins.has(row.path) && pins.get(row.path) !== row.sha256) throw Error(`Pinned source changed: ${row.path}`);
const names = [
  'editor::name_cas::tests::original_controller_cas_vectors_require_exact_owner_and_unique_entity',
  'editor::name_cas::tests::raw_replacement_requires_an_original_receiver',
  'editor::name_cas::tests::original_name_worker_delegates_the_typed_edit_and_inverse',
  'editor::name_cas::tests::cancelled_name_retains_source_until_paid_close',
  'editor::name_cas::tests::name_command_is_hidden_and_registered_for_only_its_factory',
  'editor::name_cas::tests::registered_name_dispatch_fences_revision_and_instance_and_undoes',
  'editor::name_cas::tests::selected_name_stage_mapping_matches_original_source_vectors',
  'editor::name_cas::name_stage_owner::tests::original_source_scan_matches_neutral_owner_cases_and_retires',
  'editor::name_cas::name_stage_body::tests::original_selected_name_body_matches_locale_vectors_and_retires_on_cancel',
];
const digest = sha(Buffer.from(JSON.stringify(before)));
if (process.argv.slice(2).join(' ') !== '--run') {
  console.log(JSON.stringify({ mode: 'verify-only', pinned: pins.size, tracked: before.length, digest, tests: names, executed: false }));
  process.exit(0);
}
const id = `${Date.now()}-${process.pid}`;
const capture = path.join(generated, `name-control-${id}.json`);
const evidence = path.join(generated, `name-control-${id}-sources.json`);
fs.writeFileSync(evidence, JSON.stringify({ version: 1, before, digest }) + '\n', { flag: 'wx' });
const args = ['capacity', 'run', '--memory=1800', '--cpu=1', '--', 'repo', 'cargo', '--store=shared', '--configuration=release', '--parallelism=1', `--capture=${capture}`, '--', 'test', '--manifest-path', `${ifc}/Cargo.toml`, '--locked', '-p', 'semio-s-artifact-stdio-ifc-4x3', '--lib', 'editor::name_cas::', '--', '--test-threads=1'];
console.log(JSON.stringify({ mode: 'managed-run', capture, evidence, memoryMB: 1800, cores: 1, tests: names }));
let output = '';
let overflow = false;
const child = spawn('repo', args, { cwd: root, env: { ...process.env, CARGO_BUILD_JOBS: '1' }, stdio: ['inherit', 'pipe', 'pipe'] });
for (const [stream, dest] of [[child.stdout, process.stdout], [child.stderr, process.stderr]]) stream.on('data', data => {
  dest.write(data);
  if (output.length + data.length <= 8_000_000) output += data.toString(); else overflow = true;
});
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => child.kill(signal));
child.on('error', error => { console.error(error.message); process.exitCode = 1; });
child.on('close', (code, signal) => {
  let after;
  try { after = read(); } catch (error) { console.error(`Source reread failed: ${error.message}`); process.exitCode = 1; return; }
  const stable = JSON.stringify(before) === JSON.stringify(after);
  const passed = names.filter(name => output.includes(`test ${name} ... ok`));
  const exactCount = /test result: ok\. 9 passed; 0 failed;/.test(output);
  let owner = null;
  try { const captured = JSON.parse(fs.readFileSync(capture)); owner = { status: captured.exit?.status, signal: captured.exit?.signal, completed: captured.receipt != null, command: captured.command }; } catch {}
  const ownerComplete = owner?.status === 0 && owner.signal === null && owner.completed && owner.command?.[0] === 'test';
  const receipt = { version: 1, before, after, digest, stable, code, signal, capture, owner, ownerComplete, passed, expected: names, exactCount, overflow };
  fs.writeFileSync(evidence, JSON.stringify(receipt) + '\n');
  console.log(JSON.stringify({ code, signal, stable, passed: passed.length, exactCount, ownerComplete, overflow, capture, evidence }));
  if (code !== 0 || !stable || passed.length !== names.length || !exactCount || !ownerComplete || overflow) process.exitCode = 1;
});
