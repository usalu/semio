"""🧪 Run held-Original public input acceptance against an explicit binary pair."""
from pathlib import Path
import os, shutil, subprocess, sys, tempfile
T = Path(__file__).resolve().parent
G = T/'🗑️generated'
source, native, retained, scratch = map(Path, sys.argv[1:5])
root = next(path for path in T.parents if (path/'Cargo.toml').is_file())
contract = root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/⌨️command/ingress.json'
bun = Path.home()/'Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
env = dict(os.environ, SEMIO_QUALIFICATION_SOURCE_CUT=str(source), SEMIO_PROOF_NATIVE_REPO=str(native), SEMIO_PROOF_RETAINED_REPO=str(retained), SEMIO_PROOF_INPUTS_INGRESS='1', SEMIO_NATIVE_STORAGE_BACKEND='directory-partition', SEMIO_PRIVATE_REPOSITORY_PARENT=str(scratch), SEMIO_TEST_SANDBOX=str(scratch), SEMIO_TEST_ARTIFACT_DIR=str(G/'art'), SEMIO_RUNTIME_CACHE=str(Path.home()/'Library/Caches/semio/runtimes'), SEMIO_TOOL_BUN=str(bun))
many = sys.argv[5:] == ['--many']
affected = sys.argv[5:] == ['--affected-plans']
single = sys.argv[5:] == ['--single-plan']
execute_many = sys.argv[5:] == ['--execute-many']
with tempfile.TemporaryDirectory(prefix='input-harness-', dir=scratch) as staged:
    stage = Path(staged)
    for name in ('verify-public-input-fixture.ts', 'public-inputs-ingress.json', 'input-fixture-door.ts', 'native-task-fixture-body.ts'):
        shutil.copyfile(T/name, stage/name)
    env['SEMIO_PROOF_INPUTS_CONTRACT'] = str(shutil.copyfile(contract, stage/'ingress.json'))
    if execute_many:
        env.pop('SEMIO_PROOF_INPUTS_INGRESS')
        env['SEMIO_PROOF_RUN_MANY'] = '1'
        shutil.copyfile(T/'verify-run-many-receipt.ts',stage/'verify-run-many-receipt.ts')
    if many or affected or single or execute_many:
        modules = scratch/'test-deps-ead9ba105e/node_modules'
        (stage/'node_modules').symlink_to(modules)
        env['SEMIO_PROOF_PINNED_MANY_FIXTURES'] = str(stage)
        build = contract.parents[2]
        shutil.copyfile(build.parents[1]/'🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json', stage/'mcp.json')
    if many or affected or single:
        env.pop('SEMIO_PROOF_INPUTS_INGRESS')
        env['SEMIO_PROOF_PINNED_RUN' if single else 'SEMIO_PROOF_PINNED_AFFECTED' if affected else 'SEMIO_PROOF_PINNED_RUN_MANY'] = '1'
        shutil.copyfile(build/'🧭️selection/🏃️run-many/🧬️schema/🔣️.json', stage/'law-0.json')
        shutil.copyfile(build/'🧬️schema/🚪️admission.json', stage/'law-1.json')
        shutil.copyfile(build/'📊️reporting/🧬️schema/🔣️.json', stage/'law-2.json')
        shutil.copyfile(build/'📊️reporting/🔣️policy.json', stage/'law-3.json')
        if single:
            shutil.copyfile(build/'🧬️schema/📋️project/🔣️.json', stage/'law-4.json')
    command = [str(bun), 'test', '--timeout', '150000', '-t', 'public native inputs and split' if execute_many else 'public native inputs and dry runs', str(stage/'verify-public-input-fixture.ts')]
    raise SystemExit(subprocess.run(command, cwd=stage, env=env, timeout=420 if single else 180).returncode)
