from pathlib import Path
import json, os, shutil, subprocess, sys
try:
    import resource
except ImportError:
    resource = None
here = Path(__file__).resolve().parent
build = Path(os.environ.get('PDF_COPY_BUILD', here / '🗑️generated/native-types/hub/debug/build'))
out = here / '🗑️generated/pdf-attachment-copy'
out.mkdir(parents=True, exist_ok=True)

def artifacts(package, crate):
    root = build / package
    for fingerprint in root.glob('*/fingerprint/lib-' + crate + '.json'):
        owner = fingerprint.parent.parent
        metadata = owner / 'out' / ('lib' + crate + '-' + owner.name + '.rmeta')
        library = owner / 'out' / ('lib' + crate + '-' + owner.name + '.rlib')
        mark = fingerprint.with_suffix('')
        if metadata.is_file() and library.is_file() and mark.is_file():
            yield json.loads(fingerprint.read_text()), int.from_bytes(bytes.fromhex(mark.read_text().strip()), 'little'), metadata, library

def dependency(row, name):
    return next(dep[3] for dep in row[0]['deps'] if dep[1] == name)
def matching(package, crate, fingerprint):
    return next((row for row in artifacts(package, crate) if row[1] == fingerprint), None)
jobs = [row for row in artifacts('semio-framework-job', 'semio_framework_job') if 'testkit' in json.loads(row[0]['features'])]
job = value = serde = None
for candidate in sorted(jobs, key=lambda row: row[3].stat().st_mtime_ns, reverse=True):
    candidate_value = matching('semio-framework-value', 'semio_framework_value', dependency(candidate, 'semio_framework_value'))
    fixture = matching('semio-framework-job-testing-caller', 'semio_framework_job_testing_caller', dependency(candidate, 'semio_framework_job_testing_caller'))
    candidate_serde = matching('serde_json', 'serde_json', dependency(fixture, 'serde_json')) if fixture else None
    if candidate_value and candidate_serde:
        job, value, serde = candidate, candidate_value, candidate_serde
        break
if not job: raise SystemExit('matching warm testkit job, value or fixture artifacts are absent')
rustc = os.environ.get('RUSTC') or shutil.which('rustc')
if not rustc:
    candidates = sorted((Path.home() / '.rustup/toolchains').glob('nightly-2026-07-20-*/bin/rustc*'))
    rustc = str(candidates[0]) if candidates else None
if not rustc: raise SystemExit('pinned Rust compiler is unavailable')
mode = sys.argv[1] if len(sys.argv) > 1 else 'metadata'
if mode not in ('metadata', 'link'): raise SystemExit('expected metadata or link')
target = out / ('test.rmeta' if mode == 'metadata' else ('copy-tests.exe' if os.name == 'nt' else 'copy-tests'))
args = ['--edition=2021', '--test', '--crate-name=pdf_attachment_copy', '--emit=' + mode, '-o', str(target)]
for crate, row in [('semio_framework_job', job), ('semio_framework_value', value), ('serde_json', serde)]:
    for artifact in (row[3], row[2]): args += ['--extern', f'{crate}={artifact}']
args += [f'-Ldependency={directory}' for directory in sorted(build.glob('*/*/out'))]
args += [str(here / 'pdf-attachment-copy/lib.rs')]
flags = out / 'rustc-args.txt'
flags.write_text('\n'.join(args) + '\n')
result = subprocess.run([rustc, '@' + str(flags)], capture_output=True, text=True)
(out / (mode + '.log')).write_text(result.stdout + result.stderr)
print(result.stdout + result.stderr, end='')
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss if resource else 'unavailable'
print(f'leaf {mode} exit={result.returncode} maxrss={rss}')
if result.returncode == 0 and mode == 'link':
    test = subprocess.run([str(target), '--nocapture'], capture_output=True, text=True)
    (out / 'test.log').write_text(test.stdout + test.stderr)
    print(test.stdout + test.stderr, end='')
    sys.exit(test.returncode)
sys.exit(result.returncode)
