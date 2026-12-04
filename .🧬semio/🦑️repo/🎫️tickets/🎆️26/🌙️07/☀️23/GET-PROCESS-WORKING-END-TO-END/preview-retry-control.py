import hashlib
import importlib.util
import os
import re
import json
from pathlib import Path, PurePosixPath
from urllib.parse import urlsplit
import shutil
import sys
import uuid

spec = importlib.util.spec_from_file_location('preview_retry', Path(__file__).with_name('preview-retry.py'))
classifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(classifier)


def prepare(out, tag, scenario=None, *, ticket=Path(__file__).resolve().parent):
    try:
        if not tag or Path(tag).name != tag or tag in ('.', '..'):
            return False
        scenario_name = os.environ.get('SCENARIO') if scenario is None else None
        if scenario_name:
            if not re.fullmatch(r'(?:🗑️generated/)?[a-zA-Z0-9][a-zA-Z0-9._-]*\.json', scenario_name):
                return False
            scenario = (ticket / scenario_name).read_bytes().decode('utf-8').rstrip('\n')
        elif scenario is None:
            scenario = os.environ.get('STEPS')
        if scenario is None:
            return False
        steps = json.loads(scenario)
        metadata = json.loads((out / f'{tag}-preview-metadata.json').read_text(encoding='utf-8'))
        report = json.loads((out / f'{tag}-report.json').read_text(encoding='utf-8'))
        run = report['run']
        if scenario_name and run.get('scenario') != scenario_name:
            return False
        if not isinstance(steps, list) or hashlib.sha256(scenario.encode()).hexdigest() != run['scenarioSha256'] or len(steps) != run['expectedSteps']:
            return False
        preflight = run.get('receiptFailure', {}).get('phase') == 'preflight'
        if preflight:
            path = urlsplit(run['receiptFailure']['endpoint']).path
            key = next((name for name, expected in classifier.RECEIPT_PATHS.items() if path == expected), None)
            local = os.environ.get('HUB_RECEIPT' if key == 'hubReceipt' else 'ROBOTIC_RECEIPT') if key else None
            if not local or not isinstance(run.get(key), dict) or json.loads(Path(local).read_text(encoding='utf-8')) != run[key]:
                return False
        incident_start = run['receiptFailure']['attemptStartedAt'] if preflight else min(e['at'] for e in report['consoleErrors'])
        if metadata['version'] != 1 or metadata['url'] != report['url'] or not classifier.timestamp(run['startedAt']) <= classifier.timestamp(metadata['capturedAt']) <= incident_start:
            return False
        with open(metadata['journal'], encoding='utf-8') as journal:
            events = [json.loads(line) for line in journal if line.strip()]
        listener = metadata['listener']['id']
        ancestors = [row['id'] for row in metadata['ancestors']]
        grant_subjects = []
        after_path = out / f'{tag}-preview-metadata-after.json'
        if after_path.is_file():
            after = json.loads(after_path.read_text(encoding='utf-8'))
            chain = [metadata['listener'], *metadata['ancestors']]
            if (after['version'] != 1 or after['url'] != metadata['url'] or after['endpoint'] != metadata['endpoint'] or after['journal'] != metadata['journal'] or
                [after['listener'], *after['ancestors']] != chain or
                not classifier.timestamp(metadata['capturedAt']) <= classifier.timestamp(after['capturedAt']) <= classifier.timestamp(run['finishedAt'])):
                return False
            if preflight and classifier.timestamp(after['capturedAt']) < run['receiptFailure']['failedAt']:
                return False
            after_grants = after['grants']
            for grant in metadata['grants']:
                if (grant in after_grants and isinstance(grant['id'], str) and grant['id'] and type(grant['startMs']) is int and
                    any(row['pid'] == grant['pid'] and row['id'] == grant['subject'] for row in chain)):
                    grant_subjects.append(grant['subject'])
        if not classifier.retryable(report, events, metadata['endpoint'], listener, ancestors, grant_subjects):
            return False
        start = classifier.timestamp(report['run']['startedAt'])
        end = classifier.timestamp(report['run']['finishedAt'])
        evidence = [event for event in events if event.get('id') in [listener, *ancestors] and start <= event.get('atMs', -1) <= end]
        saves = {step['save']['path'] for step in steps if 'save' in step}
        recorded = run.get('savedFiles', {})
        if set(recorded) != (set() if preflight else saves):
            return False
        evidence_files = {}
        for identifier, receipt in recorded.items():
            relative = PurePosixPath(receipt['path'])
            if relative.is_absolute() or any(segment in ('..', '.') or '\\' in segment or ':' in segment for segment in relative.parts):
                return False
            path = (out / relative).resolve()
            relative = path.relative_to(out.resolve())
            content = path.read_bytes()
            if relative in evidence_files or not content or hashlib.sha256(content).hexdigest() != receipt['sha256']:
                return False
            if identifier.startswith('@run/') and (len(relative.parts) != 2 or not relative.parts[0].startswith('files-') or relative.name != identifier.removeprefix('@run/')):
                return False
            evidence_files[relative] = content
        archive = out / f'{tag}-preview-retry-{uuid.uuid4().hex[:8]}'
        archive.mkdir()
        (archive / 'warden-evidence.jsonl').write_text(''.join(json.dumps(event, ensure_ascii=False) + '\n' for event in evidence), encoding='utf-8')
        for relative, content in evidence_files.items():
            destination = archive / 'evidence' / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(content)
        names = {f'{tag}-{suffix}' for suffix in ('report.json', 'preview-metadata.json', 'preview-metadata-after.json', 'out.txt', 'live.txt', 'attempts.txt', 'guarded.status')} | {f'{tag}.png', f'{tag}.status'}
        for path in out.iterdir():
            if path.is_file() and (path.name in names or re.fullmatch(re.escape(tag) + r'-step[0-9]+\.png', path.name)):
                shutil.move(str(path), str(archive / path.name))
        print(archive)
        return True
    except (OSError, KeyError, TypeError, ValueError, AttributeError, OverflowError):
        return False


if __name__ == '__main__':
    raise SystemExit(0 if len(sys.argv) == 3 and prepare(Path(sys.argv[1]), sys.argv[2]) else 1)
