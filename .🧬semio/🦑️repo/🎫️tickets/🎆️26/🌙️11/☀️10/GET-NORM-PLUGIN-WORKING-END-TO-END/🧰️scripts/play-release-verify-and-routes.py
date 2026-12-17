import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time

def attestations(log_path):
    marker = re.compile(r'Play selected cohort sha256:([a-f0-9]{64})\s*$')
    found = set()
    with log_path.open(encoding='utf-8', errors='replace') as log:
        for line in log:
            if match := marker.search(line):
                found.add(match.group(1))
                if len(found) > 1:
                    break
    return found


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('run_id')
    parser.add_argument('--tool', choices=['nx', 'bazel', 'semio'], default='nx')
    parser.add_argument('--timeout-seconds', type=int)
    options = parser.parse_args()
    if options.timeout_seconds is not None and options.timeout_seconds <= 0:
        parser.error('expected a positive monitoring timeout')
    if not re.fullmatch(r'\d{8}T\d{9}Z-\d+-[a-z0-9]+', options.run_id):
        parser.error('expected a managed repository run identifier')
    release = Path('.cache/f/runs') / options.run_id / 'run.json'
    target = '@semio-tech/semio-tech-play'
    start = time.monotonic()
    while True:
        try:
            state = json.loads(release.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            state = {}
        if state and state.get('id') != options.run_id:
            print('Release producer run ID does not match the requested ID.', flush=True)
            return 1
        if state.get('state') in ('done', 'succeeded', 'finished', 'failed', 'cancelled', 'complete') or state.get('finishedAtMs'):
            if state.get('exitCode') != 0:
                print('Release producer did not finish successfully.', state.get('firstFailure') or state.get('result', [])[-1:], flush=True)
                return 1
            break
        if options.timeout_seconds is not None and time.monotonic() - start > options.timeout_seconds:
            print('Observation timed out. The producer may still be active.', flush=True)
            return 2
        time.sleep(10)

    output = Path(__file__).parent.parent / '🗑️generated' / options.run_id
    output.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env.pop('SEMIO_PLAY_EXPECTED_COHORT_SHA256', None)
    env.pop('NORM_ROUTE_IDS', None)
    selected = None
    for check, suffix, route in [
        ('release-verify', 'provenance', None),
        ('test-release-norm-routes', 'din16798', 'din16798'),
        ('test-release-norm-routes', 'all-norms', None),
    ]:
        path = output / f'play-release-{suffix}.log'
        print(f'Running {check} ({suffix}); details in {path}', flush=True)
        check_env = dict(env)
        if selected is not None:
            check_env['SEMIO_PLAY_EXPECTED_COHORT_SHA256'] = selected
        if route:
            check_env['NORM_ROUTE_IDS'] = route
        with path.open('wb') as log:
            result = subprocess.run(
                ['repo', f'--tool={options.tool}', '--workers=off', 'run', f'{target}:{check}', '--configuration=release', '--parallel=1'],
                env=check_env, stdout=log, stderr=subprocess.STDOUT, check=False,
            )
        print(f'{check} ({suffix}) exited {result.returncode}', flush=True)
        if result.returncode:
            return result.returncode
        digests = attestations(path)
        if len(digests) != 1 or (selected is not None and digests != {selected}):
            print(f'{check} ({suffix}) did not attest one matching held cohort; evidence is retained.', flush=True)
            return 1
        if selected is None:
            selected = digests.pop()
            print(f'Selected verified cohort sha256:{selected}', flush=True)
    return 0

if __name__ == '__main__':
    raise SystemExit(main())
