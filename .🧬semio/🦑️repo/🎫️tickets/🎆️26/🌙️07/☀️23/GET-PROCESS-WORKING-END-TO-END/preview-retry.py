import argparse
from collections import Counter
from datetime import datetime
import json
from urllib.parse import quote, urlsplit


RECEIPT_PATHS = {
    'hubReceipt': f'/{quote("🔌️plugin-modules")}/{quote("🏭️process")}/{quote("🧾️receipt.json")}',
    'roboticReceipt': f'/{quote("🧩️extension-modules")}/{quote("🤖️process-extension-robotic")}/{quote("🧾️receipt.json")}',
}


def timestamp(value):
    parsed = datetime.fromisoformat(value.replace('Z', '+00:00'))
    if parsed.utcoffset() is None:
        raise ValueError('timestamp lacks timezone')
    return parsed.timestamp() * 1000


def retryable(report, events, endpoint, listener, ancestors, grant_subjects=()):
    try:
        url = urlsplit(endpoint)
        origin = urlsplit(report['url'])
        if url.scheme != 'ws' or url.hostname not in ('127.0.0.1', 'localhost', '::1') or url.path != '/semio-stream-mux' or url.query or url.fragment or origin.scheme != 'http' or origin.netloc != url.netloc or report['run']['url'] != report['url']:
            return False
        run = report['run']
        start, end = timestamp(run['startedAt']), timestamp(run['finishedAt'])
        steps, errors = report['stepResults'], report['consoleErrors']
        failure = run.get('receiptFailure')
        if failure is not None and failure.get('phase') == 'preflight':
            receipt = urlsplit(failure['endpoint'])
            begin, failed = failure['attemptStartedAt'], failure['failedAt']
            shape_ok = (run['passed'] is False and type(run['expectedSteps']) is int and run['expectedSteps'] > 0 and
                        type(run['ranSteps']) is int and run['ranSteps'] == 0 and run['savedFiles'] == {} and
                        steps == [] and errors == [] and report['errors'] == [] and report['all'] == [] and
                        run['failures'] == ['TimeoutError: The operation timed out.'] and failure['name'] == 'TimeoutError')
            endpoint_ok = (receipt.scheme == origin.scheme and receipt.netloc == origin.netloc and receipt.path in RECEIPT_PATHS.values() and
                           not receipt.query and not receipt.fragment)
            timing_ok = (start < end and type(begin) is int and type(failed) is int and
                         start <= begin < failed <= end and failed - begin >= 9000)
            if not (shape_ok and endpoint_ok and timing_ok and listener and grant_subjects and all(ancestors)):
                return False
            ids = [listener, *ancestors]
            def match(event, action):
                return event['version'] == 1 and event['observed'] is False and event['kind'] == 'granted' and event['id'] in grant_subjects and event['id'] in ids and event['id'].split('.')[0] == str(event['pid']) and event['action'] == action and type(event['atMs']) is int and start <= event['atMs'] <= end
            suspends = [e for e in events if match(e, 'suspend')]
            resumes = [e for e in events if match(e, 'resume')]
            return any(s['id'] == r['id'] and s['atMs'] <= begin < failed < r['atMs'] and not any(match(e, 'resume') and e['id'] == s['id'] and s['atMs'] < e['atMs'] <= failed for e in events) for s in suspends for r in resumes)
        if not (start < end and run['passed'] is False and type(run['expectedSteps']) is int and run['expectedSteps'] > 0 and run['expectedSteps'] == run['ranSteps'] == len(steps) and errors and report['errors'] == errors):
            return False
        allowed = {f'The connection to {endpoint} was interrupted while the page was loading.', f'Firefox can’t establish a connection to the server at {endpoint}.'}
        if [e for e in report['all'] if e['level'] == 'error'] != errors:
            return False
        if any(e['level'] != 'error' or e['text'] not in allowed or type(e['at']) is not int or not start <= e['at'] <= end for e in errors):
            return False
        step_errors = []
        expected_failures = ['console: ' + e['text'][:300] for e in errors]
        for step in steps:
            name, result, new = step['name'], step['result'], step['newErrors']
            if not isinstance(name, str) or not name or not isinstance(result, str) or result.startswith(('[exception]', '[timeout]')) or not isinstance(new, list) or any(x not in allowed for x in new):
                return False
            step_errors.extend(new)
            if new:
                expected_failures.append(f'step {name}: {result[:300]}')
        if Counter(step_errors) != Counter(e['text'][:400] for e in errors):
            return False
        failure = run.get('receiptFailure')
        incident = [e['at'] for e in errors]
        if failure is not None:
            receipt = urlsplit(failure['endpoint'])
            begin, failed = failure['attemptStartedAt'], failure['failedAt']
            if (failure['phase'] != 'post-scenario' or failure['name'] != 'TimeoutError' or
                receipt.scheme != origin.scheme or receipt.netloc != origin.netloc or receipt.query or receipt.fragment or
                not receipt.path.endswith('/%F0%9F%A7%BE%EF%B8%8Freceipt.json') or
                type(begin) is not int or type(failed) is not int or not start <= begin < failed <= end or failed - begin < 9000 or not grant_subjects):
                return False
            expected_failures.append('TimeoutError: The operation timed out.')
            incident.extend((begin, failed))
        if Counter(run['failures']) != Counter(expected_failures) or not listener or any(not x for x in ancestors):
            return False
        def matches(event, ids, action):
            kind = event['kind'] == 'vite' or event['kind'] == 'granted' and event['id'] in grant_subjects
            return event['version'] == 1 and event['observed'] is False and kind and event['id'] in ids and event['id'].split('.')[0] == str(event['pid']) and event['action'] == action and type(event['atMs']) is int and start <= event['atMs'] <= end
        suspends = [e for e in events if matches(e, [listener, *ancestors], 'suspend')]
        resumes = [e for e in events if matches(e, [listener, *ancestors], 'resume')]
        first, last = min(incident), max(incident)
        return any((failure is None or s['kind'] == 'granted') and r['id'] in (s['id'], listener) and s['atMs'] <= first <= last < r['atMs'] and not any(matches(e, [s['id'], listener], 'resume') and s['atMs'] < e['atMs'] <= last for e in events) for s in suspends for r in resumes)
    except (KeyError, TypeError, ValueError, AttributeError, OverflowError):
        return False


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--report', required=True)
    parser.add_argument('--journal', required=True)
    parser.add_argument('--endpoint', required=True)
    parser.add_argument('--listener-id', required=True)
    parser.add_argument('--ancestor-id', action='append', default=[])
    args = parser.parse_args()
    try:
        with open(args.report, encoding='utf-8') as f: report = json.load(f)
        with open(args.journal, encoding='utf-8') as f: events = [json.loads(line) for line in f if line.strip()]
        eligible = retryable(report, events, args.endpoint, args.listener_id, args.ancestor_id)
    except (OSError, ValueError):
        eligible = False
    print('retryable' if eligible else 'not retryable')
    return 0 if eligible else 1


if __name__ == '__main__':
    raise SystemExit(main())
