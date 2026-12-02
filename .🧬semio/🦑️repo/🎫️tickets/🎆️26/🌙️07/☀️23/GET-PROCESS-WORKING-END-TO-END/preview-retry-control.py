import hashlib
import importlib.util
import os
import re
import json
from pathlib import Path
import shutil
import sys
import uuid

spec = importlib.util.spec_from_file_location('preview_retry', Path(__file__).with_name('preview-retry.py'))
classifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(classifier)


def prepare(out, tag, scenario=None):
    try:
        if not tag or Path(tag).name != tag or tag in ('.', '..'):
            return False
        scenario = os.environ.get('STEPS') if scenario is None else scenario
        if scenario is None: return False
        steps = json.loads(scenario)
        metadata = json.loads((out / f'{tag}-preview-metadata.json').read_text(encoding='utf-8'))
        report = json.loads((out / f'{tag}-report.json').read_text(encoding='utf-8'))
        if hashlib.sha256(scenario.encode()).hexdigest() != report['run']['scenarioSha256'] or len(steps) != report['run']['expectedSteps']:
            return False
        if metadata['version'] != 1 or metadata['url'] != report['url'] or not classifier.timestamp(report['run']['startedAt']) <= classifier.timestamp(metadata['capturedAt']) <= min(e['at'] for e in report['consoleErrors']):
            return False
        with open(metadata['journal'], encoding='utf-8') as journal:
            events = [json.loads(line) for line in journal if line.strip()]
        listener = metadata['listener']['id']
        ancestors = [row['id'] for row in metadata['ancestors']]
        if not classifier.retryable(report, events, metadata['endpoint'], listener, ancestors):
            return False
        start = classifier.timestamp(report['run']['startedAt'])
        end = classifier.timestamp(report['run']['finishedAt'])
        evidence = [event for event in events if event.get('id') in [listener, *ancestors] and start <= event.get('atMs', -1) <= end]
        evidence_paths = []
        for step in steps:
            if 'save' in step:
                path = Path(step['save']['path']).resolve()
                relative = path.relative_to(out.resolve())
                if not path.is_file(): return False
                evidence_paths.append((path, relative))
        archive = out / f'{tag}-preview-retry-{uuid.uuid4().hex[:8]}'
        archive.mkdir()
        (archive / 'warden-evidence.jsonl').write_text(''.join(json.dumps(event, ensure_ascii=False) + '\n' for event in evidence), encoding='utf-8')
        for path, relative in evidence_paths:
            destination = archive / 'evidence' / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, destination)
        names = {f'{tag}-{suffix}' for suffix in ('report.json', 'preview-metadata.json', 'out.txt', 'live.txt', 'attempts.txt', 'guarded.status')} | {f'{tag}.png', f'{tag}.status'}
        for path in out.iterdir():
            if path.is_file() and (path.name in names or re.fullmatch(re.escape(tag) + r'-step[0-9]+\.png', path.name)):
                shutil.move(str(path), str(archive / path.name))
        print(archive)
        return True
    except (OSError, KeyError, TypeError, ValueError, AttributeError, OverflowError):
        return False


if __name__ == '__main__':
    raise SystemExit(0 if len(sys.argv) == 3 and prepare(Path(sys.argv[1]), sys.argv[2]) else 1)
