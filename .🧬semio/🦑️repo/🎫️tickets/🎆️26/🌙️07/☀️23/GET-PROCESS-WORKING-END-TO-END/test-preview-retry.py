import copy
import importlib.util
import json
import os
from pathlib import Path
import unittest

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location('classifier', HERE / 'preview-retry.py')
classifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(classifier)

class PreviewRetryTest(unittest.TestCase):
    def setUp(self):
        self.text = 'Firefox can’t establish a connection to the server at ws://127.0.0.1:6022/semio-stream-mux.'
        error = {'level': 'error', 'text': self.text, 'at': 2000}
        self.report = {'url': 'http://127.0.0.1:6022/', 'errors': [error], 'consoleErrors': [error], 'all': [error], 'stepResults': [{'name': 'one', 'result': 'ok', 'newErrors': [self.text]}], 'run': {'url': 'http://127.0.0.1:6022/', 'startedAt': '1970-01-01T00:00:01Z', 'finishedAt': '1970-01-01T00:00:04Z', 'expectedSteps': 1, 'ranSteps': 1, 'passed': False, 'failures': ['console: ' + self.text, 'step one: ok']}}
        self.events = [{'version': 1, 'observed': False, 'atMs': 1500, 'id': '10.a', 'pid': 10, 'kind': 'vite', 'action': 'suspend'}, {'version': 1, 'observed': False, 'atMs': 2500, 'id': '11.b', 'pid': 11, 'kind': 'vite', 'action': 'resume'}]

    def check(self, report=None, events=None):
        return classifier.retryable(report if report is not None else self.report, events if events is not None else self.events, 'ws://127.0.0.1:6022/semio-stream-mux', '11.b', ['10.a'])

    def test_confirmed_suspension(self):
        self.assertTrue(self.check())

    def test_same_ancestor_resumes_after_all_errors(self):
        events = copy.deepcopy(self.events)
        events[1].update(id='10.a', pid=10)
        self.assertTrue(self.check(events=events))
        for intervening in [
            {'version': 1, 'observed': False, 'atMs': 1900, 'id': '10.a', 'pid': 10, 'kind': 'vite', 'action': 'resume'},
            {'version': 1, 'observed': False, 'atMs': 1900, 'id': '11.b', 'pid': 11, 'kind': 'vite', 'action': 'resume'},
        ]:
            with self.subTest(intervening=intervening):
                self.assertFalse(self.check(events=[events[0], intervening, events[1]]))
        for change in ({'id': '12.c', 'pid': 12}, {'id': '10.a', 'pid': 12}, {'observed': True}):
            wrong = copy.deepcopy(events)
            wrong[1].update(change)
            self.assertFalse(self.check(events=wrong))
        unrelated = copy.deepcopy(events)
        unrelated[1].update(id='12.c', pid=12)
        self.assertFalse(classifier.retryable(self.report, unrelated, 'ws://127.0.0.1:6022/semio-stream-mux', '11.b', ['10.a', '12.c']))

    def test_cut8_archive_actual_ancestor_interval(self):
        out = HERE / '🗑️generated'
        report_path = out / 'd1202cut8-archive-focus-report.json'
        metadata_path = out / 'd1202cut8-archive-focus-preview-metadata.json'
        if not report_path.is_file() or not metadata_path.is_file(): self.skipTest('cut8 evidence unavailable')
        metadata = json.loads(metadata_path.read_text())
        journal = Path(metadata['journal'])
        if not journal.is_file(): self.skipTest('warden journal unavailable')
        report = json.loads(report_path.read_text())
        events = [json.loads(line) for line in journal.read_text().splitlines() if line.strip()]
        listener, ancestors = metadata['listener']['id'], [row['id'] for row in metadata['ancestors']]
        self.assertTrue(classifier.retryable(report, events, metadata['endpoint'], listener, ancestors))
        ancestor = next(row['id'] for row in metadata['ancestors'] if row['pid'] == 58567)
        self.assertFalse(classifier.retryable(report, [e for e in events if not (e.get('id') == ancestor and e.get('action') == 'resume')], metadata['endpoint'], listener, ancestors))

    def test_rejections(self):
        cases = []
        for mutate in [lambda r: r['run'].update(ranSteps=0), lambda r: r['run']['failures'].append('other fault'), lambda r: r['stepResults'][0].update(result='[exception] failed'), lambda r: r['stepResults'][0].update(newErrors=[]), lambda r: r['consoleErrors'][0].update(text='product error'), lambda r: r['run'].update(finishedAt=None), lambda r: r['run'].update(passed=True)]:
            r = copy.deepcopy(self.report); mutate(r); cases.append((r, self.events))
        for mutate in [lambda e: e[0].update(observed=True), lambda e: e[1].update(observed=True), lambda e: e[0].update(id='12.c'), lambda e: e[0].update(atMs=2100), lambda e: e[1].update(atMs=1900), lambda e: e[1].update(id='12.c'), lambda e: e[1].update(action='suspend'), lambda e: e[1].update(atMs=4100), lambda e: e.insert(1, {'version': 1, 'observed': False, 'atMs': 1900, 'id': '10.a', 'pid': 10, 'kind': 'vite', 'action': 'resume'})]:
            e = copy.deepcopy(self.events); mutate(e); cases.append((self.report, e))
        for report, events in cases:
            with self.subTest(report=report, events=events): self.assertFalse(self.check(report, events))

    def test_real_mixed_report(self):
        report_path = HERE / '🗑️generated/d1202published6-historyedit-focus-report.json'
        journal = Path(os.environ.get('PREVIEW_RETRY_JOURNAL', ''))
        if not report_path.is_file() or not journal.is_file(): self.skipTest('real report and PREVIEW_RETRY_JOURNAL are required')
        report = json.loads(report_path.read_text())
        events = [json.loads(line) for line in journal.read_text().splitlines() if line.strip()]
        self.assertFalse(classifier.retryable(report, events, 'ws://127.0.0.1:6022/semio-stream-mux', '18738.d1f2026a', ['18508.946d1f38']))
        clean = copy.deepcopy(report)
        clean['errors'] = clean['errors'][:3]
        clean['consoleErrors'] = clean['consoleErrors'][:3]
        clean['all'] = [x for x in clean['all'] if not (x['level'] == 'error' and x['text'].startswith('[actor]'))]
        next(s for s in clean['stepResults'] if s['name'].startswith('SS3a '))['newErrors'] = []
        clean['run']['failures'] = [x for x in clean['run']['failures'] if not x.startswith(('console: [actor]', 'step SS3a '))]
        self.assertTrue(classifier.retryable(clean, events, 'ws://127.0.0.1:6022/semio-stream-mux', '18738.d1f2026a', ['18508.946d1f38']))

if __name__ == '__main__': unittest.main()
