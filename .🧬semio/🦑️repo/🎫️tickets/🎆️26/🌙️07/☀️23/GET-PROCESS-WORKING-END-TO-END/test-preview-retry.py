import copy
import importlib.util
import json
import os
from pathlib import Path
from urllib.parse import quote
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

    def test_current_docs_errors_and_receipt_timeout(self):
        path = HERE / "🗑️generated/full-d1204-wasi-material-v10-browser-docs-report.json"
        if not path.is_file(): self.skipTest("current Docs evidence unavailable")
        report = json.loads(path.read_text())
        self.assertEqual([e["text"] for e in report["consoleErrors"]], [
            "The connection to ws://127.0.0.1:6022/semio-stream-mux was interrupted while the page was loading.",
            "Firefox can’t establish a connection to the server at ws://127.0.0.1:6022/semio-stream-mux.",
        ])
        self.assertIn("TimeoutError: The operation timed out.", report["run"]["failures"])
        first = min(e["at"] for e in report["consoleErrors"])
        last = max(e["at"] for e in report["consoleErrors"])
        events = [{"version": 1, "observed": False, "atMs": first - 1, "id": "10.a", "pid": 10, "kind": "vite", "action": "suspend"}, {"version": 1, "observed": False, "atMs": last + 1, "id": "10.a", "pid": 10, "kind": "vite", "action": "resume"}]
        self.assertFalse(self.check(report, events))
        isolated = copy.deepcopy(report)
        isolated["run"]["failures"].remove("TimeoutError: The operation timed out.")
        self.assertTrue(self.check(isolated, events))
        for event in events: event["kind"] = "granted"
        self.assertFalse(self.check(isolated, events))

    def test_grant_suspension_and_recorded_receipt_timeout(self):
        report = copy.deepcopy(self.report)
        report['run']['finishedAt'] = '1970-01-01T00:00:20Z'
        report['run']['receiptFailure'] = {'phase': 'post-scenario', 'endpoint': 'http://127.0.0.1:6022/plugin/receipt/%F0%9F%A7%BE%EF%B8%8Freceipt.json', 'attemptStartedAt': 3000, 'failedAt': 13000, 'name': 'TimeoutError'}
        report['run']['failures'].append('TimeoutError: The operation timed out.')
        events = copy.deepcopy(self.events)
        for event in events: event.update(kind='granted', id='10.a', pid=10)
        events[1]['atMs'] = 14000
        invoke = lambda r, e, grants: classifier.retryable(r, e, 'ws://127.0.0.1:6022/semio-stream-mux', '11.b', ['10.a'], grants)
        self.assertTrue(invoke(report, events, ['10.a']))
        self.assertFalse(invoke(report, events, []))
        for key, value in [('phase', 'preflight'), ('name', 'OtherError'), ('endpoint', 'http://example.test/receipt'), ('attemptStartedAt', 12000), ('failedAt', 21000)]:
            bad = copy.deepcopy(report); bad['run']['receiptFailure'][key] = value
            self.assertFalse(invoke(bad, events, ['10.a']))
        for key, value in [('id', '10.other'), ('pid', 99), ('observed', True), ('atMs', 12500)]:
            bad = copy.deepcopy(events); bad[1][key] = value
            self.assertFalse(invoke(report, bad, ['10.a']))
        bad = copy.deepcopy(report); bad['run']['failures'].append('unrelated product error')
        self.assertFalse(invoke(bad, events, ['10.a']))

    def test_post_scenario_timeout_requires_late_real_resume(self):
        report=copy.deepcopy(self.report); report['run']['finishedAt']='1970-01-01T00:00:13.050Z'
        report['run']['receiptFailure']={'phase':'post-scenario','endpoint':'http://127.0.0.1:6022/plugin/receipt/%F0%9F%A7%BE%EF%B8%8Freceipt.json','attemptStartedAt':3000,'failedAt':13000,'name':'TimeoutError'}
        report['run']['failures'].append('TimeoutError: The operation timed out.')
        events=[{'version':1,'observed':False,'atMs':at,'id':'10.a','pid':10,'kind':'granted','action':action} for at,action in [(1500,'suspend'),(14000,'resume')]]
        check=lambda r,e=events: classifier.retryable(r,e,'ws://127.0.0.1:6022/semio-stream-mux','11.b',['10.a'],['10.a'])
        self.assertFalse(check(report))
        report['run']['finishedAt']='1970-01-01T00:00:15Z'; self.assertTrue(check(report))
        bad=copy.deepcopy(report);bad['run']['failures'].append('product error');self.assertFalse(check(bad))
        bad_events=copy.deepcopy(events);bad_events[1]['observed']=True;self.assertFalse(check(report,bad_events))

    def test_preflight_receipt_paths_match_production_contract(self):
        root=HERE.resolve().parents[6]
        plugin=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
        routes=json.loads((plugin/'📇️registry/📦️deployment/🛣️routes.json').read_text())
        schema=(plugin/'🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts').read_text()
        self.assertIn('COMPONENT_RECEIPT_FILE = "🧾️receipt.json"',schema)
        components={row['pluginId']:row['directoryName'] for row in json.loads((HERE/'process-acceptance-components.json').read_text())}
        self.assertEqual(classifier.RECEIPT_PATHS, {'hubReceipt':quote(routes['plugin'])+'/'+quote(components['process'])+'/'+quote('🧾️receipt.json'), 'roboticReceipt':quote(routes['extension'])+'/'+quote(components['process-extension-robotic'])+'/'+quote('🧾️receipt.json')})
        source=(HERE/'verify-process-firefox-bidi.ts').read_text()
        self.assertLess(source.index('const metadata = previewRetryMetadata(url)'),source.index('try { await verifyServedReceipts(); }'))

    def test_preflight_receipt_timeout_requires_exact_suspension(self):
        report = {'url':'http://127.0.0.1:6022/', 'errors':[], 'consoleErrors':[], 'all':[], 'stepResults':[], 'run':{'url':'http://127.0.0.1:6022/', 'startedAt':'1970-01-01T00:00:01Z', 'finishedAt':'1970-01-01T00:00:20Z', 'expectedSteps':1, 'ranSteps':0, 'savedFiles':{}, 'passed':False, 'failures':['TimeoutError: The operation timed out.'], 'receiptFailure':{'phase':'preflight', 'endpoint':'http://127.0.0.1:6022/%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%8F%AD%EF%B8%8Fprocess/%F0%9F%A7%BE%EF%B8%8Freceipt.json', 'attemptStartedAt':3000, 'failedAt':13000, 'name':'TimeoutError'}}}
        events = [{'version':1,'observed':False,'atMs':at,'id':'10.a','pid':10,'kind':'granted','action':action} for at,action in [(2000,'suspend'),(14000,'resume')]]
        check=lambda r,e=events,g=['10.a']: classifier.retryable(r,e,'ws://127.0.0.1:6022/semio-stream-mux','11.b',['10.a'],g)
        self.assertTrue(check(report))
        robotic=copy.deepcopy(report); robotic['run']['receiptFailure']['endpoint']='http://127.0.0.1:6022'+classifier.RECEIPT_PATHS['roboticReceipt']; self.assertTrue(check(robotic))
        for mutate in [lambda r:r['run'].update(ranSteps=1),lambda r:r['run'].update(savedFiles={'x':{}}),lambda r:r['run'].update(expectedSteps=0),lambda r:r['run']['failures'].append('other'),lambda r:r['errors'].append('other'),lambda r:r['stepResults'].append({}),lambda r:r['run']['receiptFailure'].update(name='OtherError'),lambda r:r['run']['receiptFailure'].update(endpoint='http://127.0.0.1:6022/bogus/%F0%9F%A7%BE%EF%B8%8Freceipt.json'),lambda r:r['run']['receiptFailure'].update(failedAt=5000)]:
            bad=copy.deepcopy(report); mutate(bad); self.assertFalse(check(bad))
        self.assertFalse(check(report,g=[]))
        for change in ({'observed':True},{'atMs':4000},{'kind':'vite'}):
            bad=copy.deepcopy(events);bad[0].update(change);self.assertFalse(check(report,bad))
        bad=copy.deepcopy(events);bad[1]['atMs']=12000;self.assertFalse(check(report,bad))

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
