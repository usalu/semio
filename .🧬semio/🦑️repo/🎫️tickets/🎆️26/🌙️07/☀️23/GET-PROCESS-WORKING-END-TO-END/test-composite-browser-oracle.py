#!/usr/bin/env python3
"""🧪 Exercise composite browser evidence with isolated mock reports."""

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = 'historyedit world machines-all machines-update panels docs place steps transfer history viewer responsive locale tutorial-recording machines-import machines-closed-glb machines-metal machines-concrete machines-robotic reconnect edited-roundtrip viewer-copy interactions cancel-load load-trace role-cycle'.split()
OTHER = {'interactions', 'cancel-load', 'load-trace', 'role-cycle'}
PROCESS = ['a' * 64, 'b' * 64]
ROBOTIC = ['c' * 64, 'd' * 64]


def main():
    generated = ROOT / '🗑️generated'
    generated.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='oracle-test-', dir=generated) as temp:
        out = Path(temp)
        fixture_receipt = out / 'receipt.json'
        fixture_receipt.write_bytes(b'{"scenarios":{},"fixtures":{}}\n')
        fixture_hash = hashlib.sha256(fixture_receipt.read_bytes()).hexdigest()

        def report(tag, scenario):
            data = (ROOT / scenario).read_bytes().rstrip(b'\n')
            steps = json.loads(data)
            run = {'tag': tag, 'scenario': scenario, 'scenarioSha256': hashlib.sha256(data).hexdigest(), 'expectedSteps': len(steps), 'ranSteps': len(steps), 'passed': True, 'failures': [], 'hubReceipt': dict(zip(('wasmSha256', 'provenanceSha256'), PROCESS)), 'roboticReceipt': dict(zip(('wasmSha256', 'provenanceSha256'), ROBOTIC))}
            preload = 'wu-preload.js' if scenario == 'process-actions-wu.json' else None if scenario in ('process-load-trace.json', 'process-role-cycle.json') else 'actions-preload.js'
            default = b'() => { window.__ctx = []; for (const t of ["webglcontextlost","webglcontextrestored","webglcontextcreationerror"]) document.addEventListener(t, e => window.__ctx.push([t, Math.round(performance.now())]), true); }'
            run['preloadSha256'] = hashlib.sha256((ROOT / preload).read_bytes().rstrip(b'\n') if preload else default).hexdigest()
            run['fixtureReceiptSha256'] = fixture_hash
            run['savedFiles'] = {}
            for step in steps:
                if 'save' not in step:
                    continue
                identifier = step['save']['path']
                assert identifier.startswith('@run/')
                local = Path(f'files-{tag}') / identifier.removeprefix('@run/')
                content = f'{tag}: {identifier}'.encode()
                (out / local).parent.mkdir(exist_ok=True)
                (out / local).write_bytes(content)
                run['savedFiles'][identifier] = {'path': local.as_posix(), 'sha256': hashlib.sha256(content).hexdigest()}
            if scenario == 'process-actions-reconnect.json':
                run['reconnectPreloadSha256'] = hashlib.sha256((ROOT / 'reconnect-preload.js').read_bytes()).hexdigest()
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

        import renderer_evidence as renderer
        workspace = ROOT.parents[6]
        manifest = out / 'renderer.json'
        inputs = {path: hashlib.sha256((workspace / path).read_bytes()).hexdigest() for path in renderer.MODULES}
        manifest.write_text(json.dumps(inputs, ensure_ascii=False))
        viewer_path = out / 'primary-viewer-report.json'
        viewer = json.loads(viewer_path.read_text())
        proof = {'manifestSha256': hashlib.sha256(manifest.read_bytes()).hexdigest(), 'modules': {path: {'url': 'http://127.0.0.1:6022/' + path, 'sha256': 'e' * 64} for path in renderer.MODULES}}
        cmd.extend(['--renderer-manifest', str(manifest)])
        assert run(1)['cases']['viewer']['errors']
        for mutate in [lambda p: p.update(manifestSha256='0'*64), lambda p: p['modules'].pop(next(iter(p['modules']))), lambda p: next(iter(p['modules'].values())).update(url='http://elsewhere:6022/x'), lambda p: next(iter(p['modules'].values())).update(sha256='bad')]:
            broken=json.loads(json.dumps(proof)); mutate(broken); viewer['run']['renderer']=broken; viewer_path.write_text(json.dumps(viewer)); assert run(1)['cases']['viewer']['errors']
        wrong=json.loads(json.dumps(proof))
        first, second = sorted(renderer.MODULES)[:2]
        wrong['modules'][first]['url']=wrong['modules'][second]['url']
        viewer['run']['renderer']=wrong; viewer_path.write_text(json.dumps(viewer))
        assert run(1)['cases']['viewer']['errors']
        viewer['run']['renderer']=proof; viewer_path.write_text(json.dumps(viewer))
        assert run(0)['passed']
        del cmd[-2:]
        assert run(0)['passed']
        cmd.extend(['--fixture-receipt', str(fixture_receipt)])
        assert run(0)['fixtureReceiptSha256'] == fixture_hash
        cmd.append('--require-history-reference')
        assert run(1)['cases']['history-reference']['errors']
        report('primary-history-reference', 'process-actions-history-reference.json')
        assert run(0)['cases']['history-reference']['steps'] == 10
        cmd.pop()
        scenario = f'🗑️generated/{out.name}-scenario-inputs/history-capability.json'
        scenario_path = ROOT / scenario
        scenario_path.parent.mkdir()
        try:
            with scenario_path.open('x') as source:
                json.dump([{'name': 'paired capability retarget'}], source)
            cmd.extend(['--require-history-capability', scenario])
            assert run(1)['cases']['history-capability']['errors']
            report('primary-history-capability', scenario)
            assert run(0)['cases']['history-capability']['steps'] == 1
            del cmd[-2:]
        finally:
            scenario_path.unlink(missing_ok=True)
            scenario_path.parent.rmdir()

        for tag, scope in [('retry-history', ('cases', 'historyedit')), ('primary-load-trace', ('cases', 'load-trace')), ('primary-interactions', ('cases', 'interactions')), ('chain1-1-wu', ('worldChains', '1', 'reports', 'utility-1')), ('chain1-world', ('worldChains', '1', 'reports', 'world'))]:
            path = out / f'{tag}-report.json'
            original = path.read_text()
            bad = json.loads(original)
            bad['run']['preloadSha256'] = '0' * 64
            path.write_text(json.dumps(bad))
            item = run(1)
            for key in scope:
                item = item[key]
            assert 'run.preloadSha256 mismatch' in item['errors']
            path.write_text(original)

        saved_receipt = fixture_receipt.read_bytes()
        fixture_receipt.write_bytes(saved_receipt + b' ')
        mismatched = run(1)
        assert 'run.fixtureReceiptSha256 mismatch' in mismatched['cases']['transfer']['errors']
        assert 'run.fixtureReceiptSha256 mismatch' in mismatched['worldChains']['1']['reports']['utility-1']['errors']
        fixture_receipt.write_bytes(saved_receipt)
        downloaded = out / 'files-primary-transfer' / 'x-transfer-document.semio-archive'
        correct_bytes = downloaded.read_bytes()
        downloaded.write_bytes(b'changed archive')
        assert 'saved file content mismatch for @run/x-transfer-document.semio-archive' in run(1)['cases']['transfer']['errors']
        downloaded.write_bytes(correct_bytes)
        reconnect = out / 'primary-reconnect-report.json'
        correct = reconnect.read_text()
        stale = json.loads(correct)
        stale['run']['reconnectPreloadSha256'] = '0' * 64
        reconnect.write_text(json.dumps(stale))
        assert 'run.reconnectPreloadSha256 mismatch' in run(1)['cases']['reconnect']['errors']
        reconnect.write_text(correct)
        path = out / 'retry-history-report.json'
        original = json.loads(path.read_text())
        mutations = [
            lambda r: r['run'].__setitem__('scenarioSha256', '0' * 64),
            lambda r: r['run'].pop('fixtureReceiptSha256'),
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
        print('positive composite and thirteen negative evidence mutations passed')


if __name__ == '__main__':
    main()
