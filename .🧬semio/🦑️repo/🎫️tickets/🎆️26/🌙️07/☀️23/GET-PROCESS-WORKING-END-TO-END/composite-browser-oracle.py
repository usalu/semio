#!/usr/bin/env python3
"""🔎 Verify independent browser attempts and complete world chains."""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path, PurePosixPath

from browser_preload_provenance import digest as preload_digest, reconnect_digest
from renderer_evidence import sha as renderer_sha, verify_proof

ROOT = Path(__file__).resolve().parent
CASES = ('historyedit', 'world', 'machines', 'machines-all', 'machines-update', 'panels', 'docs', 'place', 'steps', 'transfer', 'history', 'viewer', 'responsive', 'locale', 'tutorial-recording', 'remove-workshop-machine', 'drop-step', 'place-de', 'remove-workshop-machine-de', 'faults', 'range', 'stock', 'hover', 'range-import', 'machines-import', 'machines-closed-glb', 'machines-metal', 'machines-concrete', 'machines-robotic', 'constraints', 'reconnect', 'edited-roundtrip', 'viewer-copy', 'interactions', 'cancel-load', 'load-trace', 'role-cycle', 'cdiag', 'cdiag2', 'cdiag3', 'idiag', 'mdiag', 'mexplore', 'open', 'pldiag', 'transferdiag', 'vdiag', 'wu', 'hprobe', 'viewer-close-diagnostic')
OTHER = frozenset(('interactions', 'cancel-load', 'load-trace', 'role-cycle'))
SAFE = re.compile(r'^[A-Za-z0-9][A-Za-z0-9_.-]{0,79}$')
IDENTITY = re.compile(r'^[0-9a-f]{64}:[0-9a-f]{64}$')


def pair(value):
    if not IDENTITY.fullmatch(value):
        raise argparse.ArgumentTypeError('identity must be wasmSha256:provenanceSha256')
    return value.split(':')


def mappings(items, keys, label):
    result = {}
    for item in items:
        key, sep, tag = item.partition('=')
        if not sep or key not in keys or key in result or not SAFE.fullmatch(tag):
            raise ValueError(f'invalid or duplicate {label}: {item}')
        result[key] = tag
    return result


def fixture(case):
    return f'process-{case}.json' if case in OTHER else f'process-actions-{case}.json'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(generated, tag, scenario, process, robotic, fixture_receipt=None, renderer_digest=None, renderer_origin="http://127.0.0.1:6022/"):
    errors = []
    evidence = {'tag': tag, 'scenario': scenario}
    try:
        raw = (ROOT / scenario).read_bytes().rstrip(b'\n')
        fixture_steps = json.loads(raw)
        names = [item['name'] for item in fixture_steps]
        if not names:
            errors.append('fixture has no steps')
        evidence['scenarioSha256'] = sha(raw)
        status = (generated / f'{tag}.status').read_text(encoding='utf-8').strip()
        if status != '0':
            errors.append(f'status={status!r}')
        report_path = generated / f'{tag}-report.json'
        report_raw = report_path.read_bytes()
        report = json.loads(report_raw)
        run = report['run']
        if renderer_digest is not None and not verify_proof(run.get('renderer'), renderer_digest, renderer_origin):
            errors.append('renderer evidence mismatch')
        evidence['reportSha256'] = sha(report_raw)
        evidence['report'] = str(report_path)
        expected = {'tag': tag, 'scenario': scenario, 'scenarioSha256': evidence['scenarioSha256'], 'expectedSteps': len(names), 'ranSteps': len(names), 'passed': True, 'failures': []}
        expected['preloadSha256'] = evidence['preloadSha256'] = preload_digest(scenario)
        if scenario == 'process-actions-reconnect.json':
            expected['reconnectPreloadSha256'] = evidence['reconnectPreloadSha256'] = reconnect_digest()
        if fixture_receipt is not None:
            expected['fixtureReceiptSha256'] = evidence['fixtureReceiptSha256'] = fixture_receipt
            saved = run.get('savedFiles')
            save_paths = {step['save']['path'] for step in fixture_steps if 'save' in step}
            if not isinstance(saved, dict) or set(saved) != save_paths:
                errors.append('saved file receipt inventory mismatch')
            else:
                evidence['savedFiles'] = saved
                for identifier, receipt in saved.items():
                    location = PurePosixPath(receipt['path'])
                    if (not identifier.startswith('@run/') or location.is_absolute() or len(location.parts) != 2 or not location.parts[0].startswith('files-') or location.name != identifier.removeprefix('@run/')):
                        errors.append(f'invalid run-local saved file {identifier}')
                        continue
                    path = (generated / location).resolve()
                    if generated.resolve() not in path.parents or sha(path.read_bytes()) != receipt['sha256']:
                        errors.append(f'saved file content mismatch for {identifier}')
        for key, value in expected.items():
            if run.get(key) != value or (key == 'passed' and run.get(key) is not True):
                errors.append(f'run.{key} mismatch')
        for key, identity in (('hubReceipt', process), ('roboticReceipt', robotic)):
            receipt = run.get(key) or {}
            if [receipt.get('wasmSha256'), receipt.get('provenanceSha256')] != identity:
                errors.append(f'{key} identity mismatch')
        results = report['stepResults']
        if [item.get('name') for item in results] != names:
            errors.append('step names/order/count mismatch')
        if any(item.get('newErrors') != [] or not isinstance(item.get('result'), str) or re.match(r'^\[(exception|timeout)\]', item['result']) for item in results):
            errors.append('step error or missing result')
        if report.get('consoleErrors') != []:
            errors.append('console errors or missing consoleErrors')
        evidence['steps'] = len(names)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        errors.append(f'{type(error).__name__}: {error}')
    return errors, evidence


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('primary_tag')
    parser.add_argument('--process', required=True, type=pair)
    parser.add_argument('--robotic', required=True, type=pair)
    parser.add_argument('--attempt', action='append', default=[])
    parser.add_argument('--world-chain', action='append', default=[])
    parser.add_argument('--fixture-receipt', type=Path)
    parser.add_argument('--renderer-manifest', type=Path)
    parser.add_argument('--renderer-manifest-sha256')
    parser.add_argument('--renderer-origin', default='http://127.0.0.1:6022/')
    parser.add_argument('--require-history-reference', action='store_true')
    parser.add_argument('--require-history-capability', action='store_true')
    parser.add_argument('--generated', type=Path, default=ROOT / '🗑️generated')
    args = parser.parse_args()
    if not SAFE.fullmatch(args.primary_tag):
        parser.error('invalid primary tag')
    cases = CASES + ('history-reference',) if args.require_history_reference else CASES
    if args.require_history_capability:
        cases += ('history-capability',)
    try:
        fixture_receipt = sha(args.fixture_receipt.read_bytes()) if args.fixture_receipt else None
        renderer_digest = renderer_sha(args.renderer_manifest.read_bytes()) if args.renderer_manifest else None
        if args.renderer_manifest_sha256 and args.renderer_manifest_sha256 != renderer_digest:
            raise ValueError('renderer manifest changed')
        attempts = mappings(args.attempt, cases, 'attempt')
        chains = mappings(args.world_chain, ('1', '2', '3'), 'world-chain')
        if len(set(attempts.values())) != len(attempts) or args.primary_tag in attempts.values():
            raise ValueError('retry tags must be distinct and fresh')
        if set(chains) != {'1', '2', '3'} or len(set(chains.values())) != 3:
            raise ValueError('three distinct world-chain tags for rounds 1, 2 and 3 are required')
        if set(chains.values()) & ({args.primary_tag} | set(attempts.values())):
            raise ValueError('world-chain tags must be distinct from primary and retries')
        report_tags = [attempts.get(case, f'{args.primary_tag}-{case}') for case in cases]
        for base in chains.values():
            report_tags.extend([f'{base}-{n}-wu' for n in range(1, 4)] + [f'{base}-world'])
        if len(report_tags) != len(set(report_tags)):
            raise ValueError('all selected report tags must be distinct')
    except (OSError, ValueError) as error:
        parser.error(str(error))
    output = {'passed': True, 'cases': {}, 'worldChains': {}}
    if fixture_receipt is not None:
        output['fixtureReceiptSha256'] = fixture_receipt
    for case in cases:
        tag = attempts.get(case, f'{args.primary_tag}-{case}')
        errors, evidence = check(args.generated, tag, fixture(case), args.process, args.robotic, fixture_receipt, renderer_digest if case == 'viewer' else None, args.renderer_origin)
        output['cases'][case] = {'errors': errors, **evidence}
    for round_id, base in sorted(chains.items()):
        errors, checks, chain_hash = [], {}, None
        try:
            chain_bytes = (args.generated / f'{base}-chain-status.txt').read_bytes()
            chain_hash = sha(chain_bytes)
            chain = chain_bytes.decode('utf-8').splitlines()
            expected_identity = f"process={' '.join(args.process)} robotic={' '.join(args.robotic)}"
            expected_lines = [expected_identity, *[f'{base}-{n} status=0 exit=0' for n in range(1, 4)], 'world status=0 exit=0', 'done fail=0']
            if chain != expected_lines:
                errors.append('chain status or identity mismatch')
        except (OSError, UnicodeError) as error:
            errors.append(f'chain status: {error}')
        for name, tag, scenario in [(f'utility-{n}', f'{base}-{n}-wu', 'process-actions-wu.json') for n in range(1, 4)] + [('world', f'{base}-world', fixture('world'))]:
            item_errors, evidence = check(args.generated, tag, scenario, args.process, args.robotic, fixture_receipt)
            checks[name] = {'errors': item_errors, **evidence}
        output['worldChains'][round_id] = {'tag': base, 'errors': errors, 'chainStatusSha256': chain_hash, 'reports': checks}
    output['passed'] = all(not case['errors'] for case in output['cases'].values()) and all(not chain['errors'] and all(not item['errors'] for item in chain['reports'].values()) for chain in output['worldChains'].values())
    print(json.dumps(output, ensure_ascii=False, separators=(',', ':')))
    return 0 if output['passed'] else 1


if __name__ == '__main__':
    sys.exit(main())
