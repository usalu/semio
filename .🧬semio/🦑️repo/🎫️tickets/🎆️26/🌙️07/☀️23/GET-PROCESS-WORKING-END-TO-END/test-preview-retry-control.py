import hashlib
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location('control', HERE / 'preview-retry-control.py')
control = importlib.util.module_from_spec(spec)
spec.loader.exec_module(control)

class ControlTest(unittest.TestCase):
    def run_scenario(self, mixed=False, canonical=False, tampered=False):
        with tempfile.TemporaryDirectory(dir=HERE / '🗑️generated') as folder:
            out = Path(folder)
            message = 'Firefox can’t establish a connection to the server at ws://127.0.0.1:6022/semio-stream-mux.'
            error = {'level': 'error', 'text': message, 'at': 2000}
            report = {'url': 'http://127.0.0.1:6022/', 'errors': [error], 'consoleErrors': [error], 'all': [error], 'stepResults': [{'name': 'step', 'result': 'ok', 'newErrors': [message]}], 'run': {'url': 'http://127.0.0.1:6022/', 'startedAt': '1970-01-01T00:00:01Z', 'finishedAt': '1970-01-01T00:00:04Z', 'expectedSteps': 1, 'ranSteps': 1, 'passed': False, 'failures': ['console: ' + message, 'step step: ok']}}
            if mixed:
                product = {'level': 'error', 'text': 'LocalQuery fault', 'at': 2100}
                report['errors'].append(product); report['consoleErrors'].append(product); report['all'].append(product)
                report['run']['failures'].append('console: LocalQuery fault')
            evidence = out / ('files-first/document.archive' if canonical else 'document.archive')
            evidence.parent.mkdir(exist_ok=True)
            evidence.write_text('first evidence')
            saved_path = '@run/document.archive' if canonical else str(evidence)
            scenario = json.dumps([{'name': 'step', 'save': {'path': saved_path}}])
            report['run']['scenarioSha256'] = hashlib.sha256(scenario.encode()).hexdigest()
            report['run']['savedFiles'] = {saved_path: {'path': evidence.relative_to(out).as_posix(), 'sha256': hashlib.sha256(evidence.read_bytes()).hexdigest()}}
            if canonical:
                report['run']['scenario'] = 'fixtures.json'
                (out / 'fixtures.json').write_text(scenario + '\n', encoding='utf-8')
            if tampered:
                evidence.write_text('changed after Firefox completed')
            journal = out / 'journal.jsonl'
            journal.write_text('\n'.join(json.dumps(x) for x in [{'version': 1, 'observed': False, 'atMs': 1500, 'id': '10.a', 'pid': 10, 'kind': 'vite', 'action': 'suspend'}, {'version': 1, 'observed': False, 'atMs': 2500, 'id': '11.b', 'pid': 11, 'kind': 'vite', 'action': 'resume'}]))
            metadata = {'version': 1, 'capturedAt': '1970-01-01T00:00:01.100Z', 'url': report['url'], 'endpoint': 'ws://127.0.0.1:6022/semio-stream-mux', 'journal': str(journal), 'listener': {'id': '11.b'}, 'ancestors': [{'id': '10.a'}]}
            (out / 'tag-preview-metadata.json').write_text(json.dumps(metadata))
            (out / 'tag-report.json').write_text(json.dumps(report))
            for name in ['out.txt', 'live.txt', 'step01.png', 'png']:
                (out / ('tag.' + name if name == 'png' else 'tag-' + name)).write_text('first')
            calls = 1
            with patch.dict(os.environ, {'SCENARIO': 'fixtures.json', 'STEPS': '[]'}):
                retry = control.prepare(out, 'tag', None if canonical else scenario, ticket=out)
            if retry:
                calls += 1
                (out / 'tag-report.json').write_text('second attempt passed')
            archives = list(out.glob('tag-preview-retry-*'))
            if mixed or tampered:
                self.assertEqual(calls, 1); self.assertEqual(archives, []); self.assertEqual(json.loads((out / 'tag-report.json').read_text()), report)
            else:
                self.assertEqual(calls, 2); self.assertEqual(len(archives), 1)
                archive = archives[0]
                for name in ['tag-report.json', 'tag-out.txt', 'tag-live.txt', 'tag-step01.png', 'tag.png', 'tag-preview-metadata.json', 'warden-evidence.jsonl']:
                    self.assertTrue((archive / name).is_file(), name)
                self.assertEqual((out / 'tag-report.json').read_text(), 'second attempt passed')
                self.assertEqual((archive / 'evidence' / evidence.relative_to(out)).read_text(), 'first evidence')

    def test_grant_must_match_both_live_lineages(self):
        with tempfile.TemporaryDirectory(dir=HERE / '🗑️generated') as folder:
            out = Path(folder)
            message = 'Firefox can’t establish a connection to the server at ws://127.0.0.1:6022/semio-stream-mux.'
            error = {'level': 'error', 'text': message, 'at': 2000}
            scenario = json.dumps([{'name': 'step'}])
            report = {'url': 'http://127.0.0.1:6022/', 'errors': [error], 'consoleErrors': [error], 'all': [error], 'stepResults': [{'name': 'step', 'result': 'ok', 'newErrors': [message]}], 'run': {'url': 'http://127.0.0.1:6022/', 'startedAt': '1970-01-01T00:00:01Z', 'finishedAt': '1970-01-01T00:00:20Z', 'expectedSteps': 1, 'ranSteps': 1, 'passed': False, 'savedFiles': {}, 'scenarioSha256': hashlib.sha256(scenario.encode()).hexdigest(), 'failures': ['console: ' + message, 'step step: ok', 'TimeoutError: The operation timed out.'], 'receiptFailure': {'phase': 'post-scenario', 'endpoint': 'http://127.0.0.1:6022/plugin/%F0%9F%A7%BE%EF%B8%8Freceipt.json', 'attemptStartedAt': 3000, 'failedAt': 13000, 'name': 'TimeoutError'}}}
            journal = out / 'journal.jsonl'
            journal.write_text('\n'.join(json.dumps({'version': 1, 'observed': False, 'atMs': at, 'id': '10.a', 'pid': 10, 'kind': 'granted', 'action': action}) for at, action in [(1500, 'suspend'), (14000, 'resume')]))
            grant = {'id': 'grant', 'pid': 10, 'reservedMegabytes': 1200, 'startMs': 500, 'subject': '10.a'}
            before = {'version': 1, 'capturedAt': '1970-01-01T00:00:01.100Z', 'url': report['url'], 'endpoint': 'ws://127.0.0.1:6022/semio-stream-mux', 'journal': str(journal), 'listener': {'id': '11.b', 'pid': 11}, 'ancestors': [{'id': '10.a', 'pid': 10}], 'grants': [grant]}
            after = dict(before, capturedAt='1970-01-01T00:00:15Z')
            (out / 'tag-report.json').write_text(json.dumps(report))
            (out / 'tag-preview-metadata.json').write_text(json.dumps(before))
            after_path = out / 'tag-preview-metadata-after.json'
            for broken in [dict(after, grants=[]), dict(after, grants=[dict(grant, id='other')]), dict(after, ancestors=[{'id': '10.other', 'pid': 10}])]:
                after_path.write_text(json.dumps(broken))
                self.assertFalse(control.prepare(out, 'tag', scenario))
                self.assertEqual(list(out.glob('tag-preview-retry-*')), [])
            after_path.write_text(json.dumps(after))
            self.assertTrue(control.prepare(out, 'tag', scenario))
            archive, = out.glob('tag-preview-retry-*')
            self.assertTrue((archive / 'tag-preview-metadata-after.json').is_file())
            self.assertEqual(json.loads((archive / 'tag-report.json').read_text()), report)

    def test_preflight_timeout_pins_scenario_and_both_live_grants(self):
        with tempfile.TemporaryDirectory(dir=HERE / '🗑️generated') as folder:
            out=Path(folder); scenario=json.dumps([{'name':'one','save':{'path':'@run/a'}}]); journal=out/'journal.jsonl'
            report={'url':'http://127.0.0.1:6022/', 'errors':[], 'consoleErrors':[], 'all':[], 'stepResults':[], 'run':{'url':'http://127.0.0.1:6022/', 'startedAt':'1970-01-01T00:00:01Z', 'finishedAt':'1970-01-01T00:00:20Z', 'expectedSteps':1, 'ranSteps':0, 'savedFiles':{}, 'passed':False, 'scenarioSha256':hashlib.sha256(scenario.encode()).hexdigest(), 'failures':['TimeoutError: The operation timed out.'], 'receiptFailure':{'phase':'preflight', 'endpoint':'http://127.0.0.1:6022/%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%8F%AD%EF%B8%8Fprocess/%F0%9F%A7%BE%EF%B8%8Freceipt.json', 'attemptStartedAt':3000, 'failedAt':13000, 'name':'TimeoutError'}}}
            journal.write_text('\n'.join(json.dumps({'version':1,'observed':False,'atMs':at,'id':'10.a','pid':10,'kind':'granted','action':action}) for at,action in [(2000,'suspend'),(14000,'resume')]))
            grant={'id':'grant','pid':10,'reservedMegabytes':1200,'startMs':500,'subject':'10.a'}
            before={'version':1,'capturedAt':'1970-01-01T00:00:01.100Z','url':report['url'],'endpoint':'ws://127.0.0.1:6022/semio-stream-mux','journal':str(journal),'listener':{'id':'11.b','pid':11},'ancestors':[{'id':'10.a','pid':10}],'grants':[grant]}
            after=dict(before,capturedAt='1970-01-01T00:00:15Z'); receipt=out/'receipt.json'; receipt.write_text('{"wasmSha256":"pinned"}')
            report['run']['hubReceipt']=json.loads(receipt.read_text())
            (out/'tag-report.json').write_text(json.dumps(report)); (out/'tag-preview-metadata.json').write_text(json.dumps(before)); after_path=out/'tag-preview-metadata-after.json'
            with patch.dict(os.environ, {'HUB_RECEIPT':str(receipt)}):
                for broken in [dict(after,grants=[]),dict(after,capturedAt='1970-01-01T00:00:12Z')]:
                    after_path.write_text(json.dumps(broken)); self.assertFalse(control.prepare(out,'tag',scenario))
                after_path.write_text(json.dumps(after)); self.assertFalse(control.prepare(out,'tag',scenario+' '))
                receipt.write_text('{"wasmSha256":"changed"}'); self.assertFalse(control.prepare(out,'tag',scenario)); receipt.write_text('{"wasmSha256":"pinned"}')
                self.assertTrue(control.prepare(out,'tag',scenario)); archive,=out.glob('tag-preview-retry-*'); self.assertTrue((archive/'tag-report.json').is_file())

    def test_recorded_mixed_report_does_not_retry(self):
        source = HERE / '🗑️generated/d1202published6-historyedit-focus-report.json'
        journal = Path(os.environ.get('PREVIEW_RETRY_JOURNAL', ''))
        if not source.is_file() or not journal.is_file(): self.skipTest('real report and PREVIEW_RETRY_JOURNAL are required')
        report = json.loads(source.read_text())
        scenario = (HERE / report['run']['scenario']).read_text().rstrip('\n')
        self.assertEqual(hashlib.sha256(scenario.encode()).hexdigest(), report['run']['scenarioSha256'])
        with tempfile.TemporaryDirectory(dir=HERE / '🗑️generated') as folder:
            out = Path(folder)
            (out / 'tag-report.json').write_text(json.dumps(report))
            (out / 'tag-preview-metadata.json').write_text(json.dumps({'version': 1, 'capturedAt': report['run']['startedAt'], 'url': report['url'], 'endpoint': 'ws://127.0.0.1:6022/semio-stream-mux', 'journal': str(journal), 'listener': {'id': '18738.d1f2026a'}, 'ancestors': [{'id': '18508.946d1f38'}]}))
            self.assertFalse(control.prepare(out, 'tag', scenario))
            self.assertEqual(list(out.glob('tag-preview-retry-*')), [])

    def test_confirmed_interruption_retries_once_and_preserves_attempt(self): self.run_scenario()
    def test_named_scenario_preserves_its_run_local_archive(self): self.run_scenario(canonical=True)
    def test_changed_run_local_archive_blocks_retry(self): self.run_scenario(canonical=True, tampered=True)
    def test_mixed_product_error_does_not_retry(self): self.run_scenario(mixed=True)

if __name__ == '__main__': unittest.main()
