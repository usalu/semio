"""🧪 Exercise grouped extension admissions with isolated fake ports and a test ledger."""
import argparse
import json
import os
from pathlib import Path
import shutil
import shlex
import signal
import subprocess
import sys
import tempfile
import time
GUARD_TEST = r'''/** 🧪 Validate both grant modes without touching the fleet ledger. */
import { strict as assert } from "node:assert";
import { requirePreflightGrant } from "./verify-preflight-grant";

const env = { SEMIO_HOST_CAPACITY_GRANT: "id", SEMIO_BUILD_PARALLEL: "1" };
const plan = { id: "id", memoryMegabytes: 2560, jobs: 1, cpu: 1 };
const grant = { id: "id", reservedMegabytes: 2560, jobs: 1, cpu: 1, retainReservation: true };
requirePreflightGrant(env, plan, grant, 2560);
requirePreflightGrant(env, { ...plan, memoryMegabytes: 1024 }, { ...grant, reservedMegabytes: 1024 });

const invalid = [
  [{}, plan, grant],
  [env, undefined, grant],
  [env, plan, undefined],
  [env, { ...plan, id: "other" }, grant],
  [env, plan, { ...grant, id: "other" }],
  [env, { ...plan, memoryMegabytes: 2559 }, grant],
  [env, plan, { ...grant, reservedMegabytes: 2559 }],
  [env, plan, { ...grant, cpu: 0 }],
  [env, plan, { ...grant, retainReservation: false }],
  [{ ...env, SEMIO_HOST_CAPACITY: "off" }, plan, grant],
  [{ SEMIO_HOST_CAPACITY_GRANT: "id" }, plan, grant],
  [{ ...env, SEMIO_BUILD_PARALLEL: "2" }, plan, grant],
  [env, { ...plan, jobs: 2 }, grant],
  [env, { ...plan, cpu: 2 }, grant],
  [env, plan, { ...grant, jobs: 2 }],
  [env, plan, { ...grant, cpu: 2 }],
] as const;
for (const [environment, candidatePlan, candidateGrant] of invalid) {
  assert.throws(() => requirePreflightGrant(environment, candidatePlan, candidateGrant, 2560));
}
console.log("Grant mode tests passed");
'''

LEDGER_TEST = r'''/** 🧪 Validate the guard against an isolated real capacity ledger. */
import { strict as assert } from "node:assert";
import { mkdirSync, rmSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { requirePreflightGrant } from "./verify-preflight-grant";

const base = join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const gate = await import(join(base, "🟦️.ts"));
const fixture = (await import(join(base, "🧪️tests/🧫️fixtures/🔣️.json"))).default;
const policy = gate.readHostCapacityPolicyV1(fixture.policy);
const directory = join(import.meta.dir, "ledger");
rmSync(directory, { recursive: true, force: true });
mkdirSync(directory);
const sample = async () => ({
  host: {
    version: 1, atMs: Date.now(), platform: "darwin", cores: 10, totalMegabytes: 32768,
    availableMegabytes: 20000, pressure: "normal", swapUsedMegabytes: 0,
    swapOutMegabytesPerSecond: 0, load: 1, openFiles: 8000, openFilesMaximum: 245760,
    attachedImages: 0,
  },
  swappedOutMegabytes: 0,
});
const request = {
  id: gate.newHostCapacityIdV1(), operation: "command", priority: "batch",
  minimumJobs: 1, preferredJobs: 1, fixedMegabytes: 0, minimumMegabytes: 2560,
  perJobMegabytes: 2560, cpuPerJob: 1, retainReservation: true,
};
const control = {
  signal: new AbortController().signal,
  remainingMilliseconds: () => null,
  publish: async () => {},
  yieldContinuation: async () => {},
};
try {
  await gate.withHostCapacityV1({
    directory, policy, request, control, environment: { SEMIO_LANGUAGE: "en" },
    sample, write: () => {},
  }, async (handle: { environment: Record<string, string> }) => {
    const env = {
      ...handle.environment, SEMIO_HOST_CAPACITY_DIRECTORY: directory,
      SEMIO_LANGUAGE: "en", SEMIO_BUILD_PARALLEL: "1",
    };
    const plan = gate.readHostCapacityPlanV1(env);
    const grant = gate.readLiveHostCapacityReservationV1(env, policy);
    requirePreflightGrant(env, plan, grant, 2560);
    assert.throws(() => requirePreflightGrant({ ...env, SEMIO_HOST_CAPACITY_GRANT: "other" }, plan, grant, 2560));
    assert.throws(() => requirePreflightGrant({ ...env, SEMIO_HOST_CAPACITY: "off" }, plan, grant, 2560));
    const row = join(directory, "grants", plan.id + ".json");
    const original = readFileSync(row, "utf8");
    try {
      writeFileSync(row, JSON.stringify({ ...JSON.parse(original), lentSinceMs: Date.now() }));
      assert.equal(gate.readLiveHostCapacityReservationV1(env, policy), undefined);
    } finally {
      writeFileSync(row, original);
    }
  });
  console.log("Authenticated isolated ledger grant passed");
} finally {
  rmSync(directory, { recursive: true, force: true });
}
'''

def ticket_root():
    return next((path for path in Path(__file__).resolve().parents if (path / '🎫️ticket.json').is_file()))

def launch():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-dir', type=Path)
    args = parser.parse_args()
    ticket = ticket_root()
    source = (args.source_dir or ticket).resolve()
    root = ticket.parents[6]
    generated = ticket / '🗑️generated'
    generated.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='xb-', dir=generated) as folder:
        scratch = Path(folder)
        for name in ('rebuild-process-acceptance.sh', 'hub-build.sh', 'verify-preflight-grant.ts'):
            shutil.copy2(source / name, scratch / name)
        (scratch / 'guard.test.ts').write_text(GUARD_TEST)
        (scratch / 'guard-ledger.test.ts').write_text(LEDGER_TEST)
        for name in ('guard.test.ts', 'guard-ledger.test.ts'):
            subprocess.run(['repo', 'tools', 'exec', '--light', 'bun', '--', str(scratch / name)], cwd=root, check=True)
        subprocess.run([sys.executable, '-B', __file__, '--fixture', str(scratch)], cwd=root, check=True, timeout=120)
if len(sys.argv) != 3 or sys.argv[1] != '--fixture':
    launch()
    sys.exit(0)
T = Path(sys.argv[2]).resolve()
G = T / '🗑️generated'
shutil.rmtree(G, ignore_errors=True)
G.mkdir()
for old in T.glob('t-*'):
    old.unlink()
for script in ('rebuild-process-acceptance.sh', 'hub-build.sh'):
    (T / script).chmod(493)
BIN = T / 'bin'
BIN.mkdir(exist_ok=True)
SNAPSHOT = T / 's'
COMPONENTS = ['process', 'process-extension-robotic', 'process-extension-wood', 'process-extension-concrete', 'process-extension-metal']
WORKSPACES = ['🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust', '✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component/📦️packages/🦀️rust', '✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/📦️packages/🦀️rust', '✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component/📦️packages/🦀️rust', '✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/📦️packages/🦀️rust']
for path in WORKSPACES:
    manifest = SNAPSHOT / path / 'Cargo.toml'
    manifest.parent.mkdir(parents=True, exist_ok=True)
    manifest.write_text('[package]\nname="fake"\n')

def executable(path, body):
    script = path.with_name(path.name + '.py')
    script.write_text(body)
    path.write_text('#!/bin/sh\nexec ' + shlex.quote(sys.executable) + ' ' + shlex.quote(str(script)) + ' "$@"\n')
    path.chmod(493)
if os.name != 'nt':
    interpreter = T / 'python with spaces'
    interpreter.symlink_to(sys.executable)
    wrapped = T / 'fake wrapper with spaces'
    original_executable = sys.executable
    try:
        sys.executable = str(interpreter)
        executable(wrapped, 'import sys\nprint(sys.argv[1])\n')
    finally:
        sys.executable = original_executable
    probe = subprocess.run([str(wrapped), 'argument with spaces'], capture_output=True, text=True, check=True)
    assert probe.stdout.strip() == 'argument with spaces'

executable(BIN / 'repo', r'''import json, os, sys
args = sys.argv[1:]
with open(os.environ['FAKE_ADMISSION_LOG'], 'a') as log:
    log.write(json.dumps(args) + '\n')
if args[:2] == ['capacity', 'run']:
    mem = int(next((x.split('=', 1)[1] for x in args if x.startswith('--memory='))))
    env = os.environ.copy()
    env['SEMIO_HOST_CAPACITY_GRANT'] = 'fake'
    env['SEMIO_HOST_CAPACITY_PLAN'] = json.dumps({'id': 'fake', 'memoryMegabytes': mem, 'jobs': int(env.get('FAKE_PLAN_JOBS', '1')), 'cpu': 1})
    env['SEMIO_BUILD_PARALLEL'] = env.get('FAKE_PARENT_PARALLEL', '1')
    command = args[args.index('--') + 1:]
    os.execvpe(command[0], command, env)
if 'list' in args:
    print('\n'.join(['process', 'process-extension-robotic', 'process-extension-wood', 'process-extension-concrete', 'process-extension-metal']))
    sys.exit(0)
if 'proof' in args:
    sys.exit(91)
if '--check-scheduler-loss' in args:
    from pathlib import Path
    sys.exit(0 if 'error: scheduler lost the job runner; resubmit' in Path(args[-4]).read_text() else 1)
sys.exit(1)
''')
executable(T / 'fake-bun', r'''import json, os, sys
plan = json.loads(os.environ.get('SEMIO_HOST_CAPACITY_PLAN', 'null'))
minimum = 2560 if sys.argv[2:] == ['--extension-build'] else 1024
with open(os.environ['FAKE_GUARD_LOG'], 'a') as log:
    log.write(str(minimum) + '\n')
if os.environ.get('SEMIO_HOST_CAPACITY') == 'off' or not isinstance(plan, dict) or plan.get('id') != os.environ.get('SEMIO_HOST_CAPACITY_GRANT') or (plan.get('memoryMegabytes', 0) < minimum) or (os.environ.get('FAKE_BAD_GRANT') == '1') or (minimum == 2560 and (os.environ.get('FAKE_BAD_EXTENSION') == '1' or (os.environ.get('FAKE_BAD_AFTER') and os.path.exists(os.environ['FAKE_BAD_AFTER'])) or os.environ.get('SEMIO_BUILD_PARALLEL') != '1' or (plan.get('jobs') != 1) or (plan.get('cpu') != 1))):
    sys.exit(17)
''')
executable(T / 'hub-cargo.sh', r'''import os, signal, sys, time
from pathlib import Path
workspace = os.environ['HUB_CARGO_WORKSPACE']
rows = [('🌎️hub', 'process'), ('🤖️robotic', 'process-extension-robotic'), ('🪵️wood', 'process-extension-wood'), ('🧱️concrete', 'process-extension-concrete'), ('🔩️metal', 'process-extension-metal')]
component = next((name for key, name in rows if key in workspace))
with open(os.environ['FAKE_CARGO_LOG'], 'a') as log:
    log.write(sys.argv[1] + ' ' + component + ' ' + os.environ['HUB_CARGO_SOURCE_DIGEST'] + ' ' + os.environ.get('SEMIO_BUILD_PARALLEL', 'absent') + '\n')
if '--locked' not in sys.argv:
    sys.exit(19)
tag = os.environ['PROCESS_ACCEPTANCE_SOURCE_TAG']
out = Path(__file__).parent / '🗑️generated'
graph = out / f'{tag}-locked-unit-graph-{component}.json'
receipt = out / f'{tag}-locked-unit-graph-{component}.receipt.json'
if sys.argv[1] == 'preflight':
    graph.write_text(component)
    receipt.write_text(os.environ['HUB_CARGO_SOURCE_DIGEST'])
    sys.exit(0)
if not graph.is_file() or graph.read_text() != component or (not receipt.is_file()) or (receipt.read_text() != os.environ['HUB_CARGO_SOURCE_DIGEST']):
    sys.exit(18)
if os.environ.get('FAKE_BLOCK') == component:

    def cancelled(_signal, _frame):
        Path(os.environ['FAKE_BLOCK_TERMINAL']).write_text(str(os.getpid()))
        sys.exit(143)
    signal.signal(signal.SIGTERM, cancelled)
    Path(os.environ['FAKE_BLOCK_READY']).write_text(str(os.getpid()))
    while True:
        time.sleep(1)
if os.environ.get('FAKE_RETRY') == component and (not Path(os.environ['FAKE_RETRY_MARK']).exists()):
    Path(os.environ['FAKE_RETRY_MARK']).write_text('lost')
    print('error: scheduler lost the job runner; resubmit')
    sys.exit(3)
if os.environ.get('FAKE_FAIL') == component:
    print('error[E0001]: fake failure')
    sys.exit(7)
target = Path(os.environ['CARGO_TARGET_DIR']) / 'wasm32-wasip2' / 'wasm-prototype'
target.mkdir(parents=True, exist_ok=True)
(target / (component + '.wasm')).write_text(component)
(target / (component + '.wasm.build-start')).write_text(os.environ['HUB_CARGO_SOURCE_DIGEST'])
print('    Finished `wasm-prototype`')
''')
(T / 'process-build-failure.py').write_text('print("{}")\n')

def run_case(tag, **extra):
    source = {'consistent': True, 'liveRoot': str(T.parents[6]), 'snapshotRoot': str(SNAPSHOT), 'digest': 'sha256:' + 'a' * 64}
    (G / f'acceptance-source-{tag}.json').write_text(json.dumps(source))
    admissions, guard, cargo = (T / f'{tag}-{name}.jsonl' for name in ('admission', 'guard', 'cargo'))
    env = os.environ | {'V': tag, 'BUN_BINARY': str(T / 'fake-bun'), 'PATH': str(BIN) + os.pathsep + os.environ.get('PATH', ''), 'PROCESS_ACCEPTANCE_ALL_COMPONENTS': '1', 'PROCESS_ACCEPTANCE_SOURCE_TAG': tag, 'PROCESS_ACCEPTANCE_ISOLATED_TARGET': '1', 'HUB_MEMORY': '4096', 'ROBOTIC_HUB_MEMORY': '2560', 'MATERIAL_HUB_MEMORY': '2560', 'HUB_CPU': '1', 'HUB_ATTEMPTS': '1', 'HUB_SCHEDULER_RETRY_SLEEP': '0', 'PUBLISH_AFTER_PREVIEW_STOP': '', 'BROWSER_AFTER_NATIVE': '', 'FAKE_ADMISSION_LOG': str(admissions), 'FAKE_GUARD_LOG': str(guard), 'FAKE_CARGO_LOG': str(cargo)} | extra
    return (subprocess.Popen(['zsh', str(T / 'rebuild-process-acceptance.sh')], cwd=T, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=os.name != 'nt'), admissions, guard, cargo)

def output(process):
    stdout, stderr = process.communicate(timeout=20)
    return (process.returncode, stdout.decode(errors='replace'), stderr.decode(errors='replace'))

def commands(path):
    return [json.loads(line) for line in path.read_text().splitlines()]

def build_lines(path):
    return [line for line in path.read_text().splitlines() if line.startswith('build ')]
run, admissions, guard, cargo = run_case('t-good')
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
assert (G / 't-good.status').read_text() == 'dependency-proof status=91\n'
requests = [r for r in commands(admissions) if r[:2] == ['capacity', 'run']]
assert sum(('--extension-group' in r for r in requests)) == 1, requests
assert [next((a for a in r if a.startswith('--memory='))) for r in requests] == ['--memory=1024', '--memory=4096', '--memory=2560'], requests
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS
assert guard.read_text().splitlines().count('2560') == 4
for component in COMPONENTS:
    assert (G / f't-good-build-{component}.txt').is_file(), component
    target = G / 'native-t-good' / 'target/wasm32-wasip2/wasm-prototype'
    assert (target / f'{component}.wasm.build-start').read_text() == 'sha256:' + 'a' * 64
    assert (G / f't-good-locked-unit-graph-{component}.json').read_text() == component
    assert (G / f't-good-locked-unit-graph-{component}.receipt.json').read_text() == 'sha256:' + 'a' * 64
assert (G / 't-good-extension.phase').read_text().strip() == COMPONENTS[-1]
for name in ('hub', 'robotic', 'wood', 'concrete', 'metal'):
    assert (G / f'{name}-build-t-good.done').read_text().strip() == 'exit 0'
direct_env = os.environ | {'V': 't-good', 'BUN_BINARY': str(T / 'fake-bun'), 'PATH': str(BIN) + os.pathsep + os.environ.get('PATH', ''), 'PROCESS_ACCEPTANCE_ALL_COMPONENTS': '1', 'PROCESS_ACCEPTANCE_SOURCE_TAG': 't-good', 'PROCESS_ACCEPTANCE_ISOLATED_TARGET': '1', 'SEMIO_HOST_CAPACITY_GRANT': 'fake', 'SEMIO_HOST_CAPACITY_PLAN': json.dumps({'id': 'fake', 'memoryMegabytes': 2560, 'jobs': 1, 'cpu': 1}), 'SEMIO_BUILD_PARALLEL': '1', 'FAKE_GUARD_LOG': str(guard), 'FAKE_CARGO_LOG': str(cargo)}
before = cargo.read_text()
for component in ('process', 'process-extension-unknown'):
    refused = subprocess.run(['zsh', str(T / 'hub-build.sh'), component, '--build-inherited'], cwd=T, env=direct_env, capture_output=True, text=True)
    assert refused.returncode == 2 and cargo.read_text() == before, (component, refused.returncode, refused.stderr)
for change in ({'PROCESS_ACCEPTANCE_SOURCE_TAG': 'other'}, {'PROCESS_ACCEPTANCE_ISOLATED_TARGET': '0'}, {'PROCESS_ACCEPTANCE_ALL_COMPONENTS': '0'}):
    env = direct_env | change | {'V': 't-invalid-group'}
    refused = subprocess.run(['zsh', str(T / 'rebuild-process-acceptance.sh'), '--extension-group', *COMPONENTS[1:]], cwd=T, env=env, capture_output=True, text=True)
    assert refused.returncode == 2 and cargo.read_text() == before, (change, refused.returncode, refused.stderr)
(G / 't-stale-extension.phase').write_text('process-extension-wood\n')
run, admissions, guard, cargo = run_case('t-stale')
code, stdout, stderr = output(run)
assert code == 1 and (not admissions.exists()) and (not cargo.exists()), (code, stdout, stderr)
assert not (G / 't-stale.claim').exists()
run, admissions, guard, cargo = run_case('t-fail', FAKE_FAIL='process-extension-wood')
code, stdout, stderr = output(run)
assert code == 7, (code, stdout, stderr)
assert (G / 't-fail.status').read_text() == 'build:process-extension-wood status=7\n'
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:3]
assert not (G / 't-fail-build-process-extension-concrete.txt').exists()
assert (G / 'wood-build-t-fail.done').read_text().strip() == 'exit 7'
run, admissions, guard, cargo = run_case('t-override', ROBOTIC_HUB_MEMORY='4096')
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
requests = [r for r in commands(admissions) if r[:2] == ['capacity', 'run']]
assert not any(('--extension-group' in r for r in requests))
assert [next((a for a in r if a.startswith('--memory='))) for r in requests] == ['--memory=1024', '--memory=4096', '--memory=4096', '--memory=2560', '--memory=2560', '--memory=2560']
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS
run, admissions, guard, cargo = run_case('t-cpu', HUB_CPU='2')
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
requests = [r for r in commands(admissions) if r[:2] == ['capacity', 'run']]
assert not any(('--extension-group' in r for r in requests))
assert all(('--cpu=2' in r for r in requests[1:]))
retry_mark = T / 't-retry-mark'
run, admissions, guard, cargo = run_case('t-retry', FAKE_RETRY='process-extension-wood', FAKE_RETRY_MARK=str(retry_mark))
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:3] + [COMPONENTS[2]] + COMPONENTS[3:]
assert sum(('--extension-group' in r for r in commands(admissions))) == 1
assert len((G / 'wood-build-t-retry-attempts.txt').read_text().splitlines()) == 3
retry_mark = T / 't-retry-standalone-mark'
run, admissions, guard, cargo = run_case('t-retry-standalone', ROBOTIC_HUB_MEMORY='4096', FAKE_RETRY='process-extension-wood', FAKE_RETRY_MARK=str(retry_mark))
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:3] + [COMPONENTS[2]] + COMPONENTS[3:]
assert len([r for r in commands(admissions) if r[:2] == ['capacity', 'run']]) == 7
retry_mark = T / 't-lost-grant-mark'
run, admissions, guard, cargo = run_case('t-lost-grant', FAKE_RETRY='process-extension-wood', FAKE_RETRY_MARK=str(retry_mark), FAKE_BAD_AFTER=str(retry_mark))
code, stdout, stderr = output(run)
assert code == 17, (code, stdout, stderr)
assert (G / 't-lost-grant.status').read_text() == 'build:process-extension-wood status=17\n'
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:3]
run, admissions, guard, cargo = run_case('t-force', FAKE_PARENT_PARALLEL='9')
code, stdout, stderr = output(run)
assert code == 91, (code, stdout, stderr)
assert all((line.split()[3] == '1' for line in build_lines(cargo)[1:]))
run, admissions, guard, cargo = run_case('t-bad-plan', FAKE_PLAN_JOBS='2')
code, stdout, stderr = output(run)
assert code == 17, (code, stdout, stderr)
assert (G / 't-bad-plan.status').read_text() == 'build:process-extension-robotic status=17\n'
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:1]
run, admissions, guard, cargo = run_case('t-bad-extension', FAKE_BAD_EXTENSION='1')
code, stdout, stderr = output(run)
assert code == 17, (code, stdout, stderr)
assert (G / 't-bad-extension.status').read_text() == 'build:process-extension-robotic status=17\n'
assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:1]
assert (G / 'robotic-build-t-bad-extension.done').read_text().strip() == 'exit 17'
run, admissions, guard, cargo = run_case('t-bad', FAKE_BAD_GRANT='1')
code, stdout, stderr = output(run)
assert code != 0 and (not cargo.exists()), (code, stdout, stderr)
assert (G / 't-bad.status').read_text().startswith('lock-preflight status=')
if os.name != 'nt':
    ready = T / 't-cancel-ready'
    terminal = T / 't-cancel-terminal'
    run, admissions, guard, cargo = run_case('t-cancel', FAKE_BLOCK='process-extension-wood', FAKE_BLOCK_READY=str(ready), FAKE_BLOCK_TERMINAL=str(terminal))
    deadline = time.monotonic() + 15
    try:
        while not ready.exists() and time.monotonic() < deadline:
            assert run.poll() is None
            time.sleep(0.02)
        assert ready.exists(), 'fake child did not reach blocked build'
        os.killpg(run.pid, signal.SIGTERM)
        code, stdout, stderr = output(run)
        assert code != 0, (code, stdout, stderr)
        assert (G / 't-cancel.status').read_text().startswith('build:process-extension-wood status='), (G / 't-cancel.status').read_text()
        assert [line.split()[1] for line in build_lines(cargo)] == COMPONENTS[:3]
        deadline = time.monotonic() + 5
        while not terminal.exists() and time.monotonic() < deadline:
            time.sleep(0.02)
        assert terminal.read_text() == ready.read_text()
    finally:
        if run.poll() is None:
            try:
                os.killpg(run.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            run.wait(timeout=5)
print('Staged shell admission, sequence, failure, fallback and cancellation passed')
