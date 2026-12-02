#!/usr/bin/env python3
"""🔎 Verify independent browser attempts and complete world chains."""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = ('historyedit', 'world', 'machines-all', 'machines-update', 'panels', 'docs', 'place', 'steps', 'transfer', 'history', 'viewer', 'machines-import', 'machines-metal', 'machines-concrete', 'machines-robotic', 'interactions', 'cancel-load', 'load-trace', 'role-cycle')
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


def check(generated, tag, scenario, process, robotic):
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
        evidence['reportSha256'] = sha(report_raw)
        evidence['report'] = str(report_path)
        expected = {'tag': tag, 'scenario': scenario, 'scenarioSha256': evidence['scenarioSha256'], 'expectedSteps': len(names), 'ranSteps': len(names), 'passed': True, 'failures': []}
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
    parser.add_argument('--generated', type=Path, default=ROOT / '🗑️generated')
    args = parser.parse_args()
    if not SAFE.fullmatch(args.primary_tag):
        parser.error('invalid primary tag')
    try:
        attempts = mappings(args.attempt, CASES, 'attempt')
        chains = mappings(args.world_chain, ('1', '2', '3'), 'world-chain')
        if len(set(attempts.values())) != len(attempts) or args.primary_tag in attempts.values():
            raise ValueError('retry tags must be distinct and fresh')
        if set(chains) != {'1', '2', '3'} or len(set(chains.values())) != 3:
            raise ValueError('three distinct world-chain tags for rounds 1, 2 and 3 are required')
        if set(chains.values()) & ({args.primary_tag} | set(attempts.values())):
            raise ValueError('world-chain tags must be distinct from primary and retries')
        report_tags = [attempts.get(case, f'{args.primary_tag}-{case}') for case in CASES]
        for base in chains.values():
            report_tags.extend([f'{base}-{n}-wu' for n in range(1, 4)] + [f'{base}-world'])
        if len(report_tags) != len(set(report_tags)):
            raise ValueError('all selected report tags must be distinct')
    except ValueError as error:
        parser.error(str(error))
    output = {'passed': True, 'cases': {}, 'worldChains': {}}
    for case in CASES:
        tag = attempts.get(case, f'{args.primary_tag}-{case}')
        errors, evidence = check(args.generated, tag, fixture(case), args.process, args.robotic)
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
            item_errors, evidence = check(args.generated, tag, scenario, args.process, args.robotic)
            checks[name] = {'errors': item_errors, **evidence}
        output['worldChains'][round_id] = {'tag': base, 'errors': errors, 'chainStatusSha256': chain_hash, 'reports': checks}
    output['passed'] = all(not case['errors'] for case in output['cases'].values()) and all(not chain['errors'] and all(not item['errors'] for item in chain['reports'].values()) for chain in output['worldChains'].values())
    print(json.dumps(output, ensure_ascii=False, separators=(',', ':')))
    return 0 if output['passed'] else 1


if __name__ == '__main__':
    sys.exit(main())
