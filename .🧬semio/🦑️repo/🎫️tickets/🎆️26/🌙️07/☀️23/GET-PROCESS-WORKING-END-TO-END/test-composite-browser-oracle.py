#!/usr/bin/env python3
"""🧪 Exercise composite browser evidence with isolated mock reports."""

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = 'historyedit world machines-all machines-update panels docs place steps transfer history viewer machines-import machines-metal machines-concrete machines-robotic interactions cancel-load load-trace role-cycle'.split()
OTHER = {'interactions', 'cancel-load', 'load-trace', 'role-cycle'}
PROCESS = ['a' * 64, 'b' * 64]
ROBOTIC = ['c' * 64, 'd' * 64]


def main():
    generated = ROOT / '🗑️generated'
    generated.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='oracle-test-', dir=generated) as temp:
        out = Path(temp)

        def report(tag, scenario):
            data = (ROOT / scenario).read_bytes().rstrip(b'\n')
            steps = json.loads(data)
            run = {'tag': tag, 'scenario': scenario, 'scenarioSha256': hashlib.sha256(data).hexdigest(), 'expectedSteps': len(steps), 'ranSteps': len(steps), 'passed': True, 'failures': [], 'hubReceipt': dict(zip(('wasmSha256', 'provenanceSha256'), PROCESS)), 'roboticReceipt': dict(zip(('wasmSha256', 'provenanceSha256'), ROBOTIC))}
            value = {'run': run, 'stepResults': [{'name': step['name'], 'result': 'ok', 'newErrors': []} for step in steps], 'consoleErrors': []}
            (out / f'{tag}.status').write_text('0\n')
            (out / f'{tag}-report.json').write_text(json.dumps(value))
            return value

        for case in CASES:
            report(f'primary-{case}', f'process-{case}.json' if case in OTHER else f'process-actions-{case}.json')
        report('retry-history', 'process-actions-historyedit.json')
        for n in range(1, 4):
            base = f'chain{n}'
            for k in range(1, 4):
                report(f'{base}-{k}-wu', 'process-actions-wu.json')
            report(f'{base}-world', 'process-actions-world.json')
            (out / f'{base}-chain-status.txt').write_text('\n'.join([f"process={' '.join(PROCESS)} robotic={' '.join(ROBOTIC)}", *[f'{base}-{k} status=0 exit=0' for k in range(1, 4)], 'world status=0 exit=0', 'done fail=0', '']))
        cmd = [sys.executable, str(ROOT / 'composite-browser-oracle.py'), 'primary', '--process', ':'.join(PROCESS), '--robotic', ':'.join(ROBOTIC), '--generated', str(out), '--attempt', 'historyedit=retry-history']
        for n in range(1, 4):
            cmd.extend(['--world-chain', f'{n}=chain{n}'])

        def run(expected):
            result = subprocess.run(cmd, capture_output=True, text=True, check=False)
            assert result.returncode == expected, result.stderr + result.stdout[:1000]
            return json.loads(result.stdout)

        assert run(0)['passed']
        path = out / 'retry-history-report.json'
        original = json.loads(path.read_text())
        mutations = [
            lambda r: r['run'].__setitem__('scenarioSha256', '0' * 64),
            lambda r: r['run']['hubReceipt'].__setitem__('provenanceSha256', '0' * 64),
            lambda r: r['stepResults'].reverse(),
            lambda r: r['consoleErrors'].append({'text': 'failure'}),
            lambda r: r['stepResults'][0]['newErrors'].append('failure'),
            lambda r: r['run'].__setitem__('tag', 'wrong'),
            lambda r: r.__setitem__('run', []),
        ]
        for mutate in mutations:
            broken = json.loads(json.dumps(original))
            mutate(broken)
            path.write_text(json.dumps(broken))
            assert run(1)['cases']['historyedit']['errors']
        path.write_text(json.dumps(original))
        status = out / 'chain2-2-wu.status'
        status.write_text('1\n')
        assert run(1)['worldChains']['2']['reports']['utility-2']['errors']
        status.write_text('0\n')
        chain = out / 'chain3-chain-status.txt'
        chain.write_text(chain.read_text().replace('done fail=0', 'done fail=1'))
        assert run(1)['worldChains']['3']['errors']
        print('positive composite and nine negative evidence mutations passed')


if __name__ == '__main__':
    main()
