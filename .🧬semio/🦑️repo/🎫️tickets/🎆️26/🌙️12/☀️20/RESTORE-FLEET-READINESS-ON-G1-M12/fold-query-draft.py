import json, re

HLC = re.compile(r'^\d{13}-\d{6}-[a-z0-9][a-z0-9-]*$')
ORIGIN = re.compile(r'^[a-z0-9][a-z0-9-]*$')
SHA = re.compile(r'^[a-f0-9]{64}$')


def path_ok(path):
    return isinstance(path, str) and 0 < len(path) <= 256 and not path.startswith('/') and '\\' not in path and '\0' not in path and all(part not in ('', '.', '..') for part in path.split('/'))


def row_ok(row):
    if not isinstance(row, dict) or row.get('operation') not in ('put', 'delete', 'link') or not isinstance(row.get('hlc'), str) or not HLC.fullmatch(row['hlc']):
        return False
    operation = row['operation']
    if operation == 'put':
        return set(row) == {'operation', 'hlc', 'sha256'} and isinstance(row['sha256'], str) and bool(SHA.fullmatch(row['sha256']))
    if operation == 'delete':
        return set(row) == {'operation', 'hlc'}
    return set(row) == {'operation', 'hlc', 'target'} and isinstance(row['target'], str) and 0 < len(row['target']) <= 4096


def observe(request, view, _events):
    result = {'version': 1, 'nonce': 'invalid', 'decision': 'refused', 'reason': 'request', 'scope': 'local-fold', 'mayPublish': False, 'rows': [], 'cursors': None, 'evidence': None}
    if not isinstance(request, dict) or set(request) != {'version', 'nonce', 'paths'} or type(request['version']) is not int or request['version'] != 1 or not isinstance(request['nonce'], str) or not 1 <= len(request['nonce']) <= 128:
        return result
    result['nonce'] = request['nonce']
    paths = request['paths']
    if not isinstance(paths, list) or not 1 <= len(paths) <= 42 or not all(path_ok(path) for path in paths) or len(set(paths)) != len(paths) or len(json.dumps(request, ensure_ascii=True).encode()) > 16384:
        return result
    result['reason'] = 'unproven'
    if not isinstance(view, dict) or view.get('basis') not in ('save', 'journal') or type(view.get('readFaults')) is not int or view.get('readFaults') != 0 or type(view.get('pendingReads')) is not int or view.get('pendingReads') != 0 or any(view.get(name) is not False for name in ('refolding', 'seedActive', 'proofActive')):
        return result
    cursors, rows = view.get('cursors'), view.get('rows')
    if not isinstance(cursors, dict) or not cursors or len(cursors) > 512 or any(not isinstance(origin, str) or not ORIGIN.fullmatch(origin) or not isinstance(cursor, dict) or set(cursor) != {'segment', 'bytes'} or any(type(cursor[key]) is not int or cursor[key] < 0 for key in ('segment', 'bytes')) for origin, cursor in cursors.items()) or not isinstance(rows, dict):
        return result
    if type(view.get('epochBefore')) is not int or type(view.get('epochAfter')) is not int or view['epochBefore'] < 0 or view['epochBefore'] != view['epochAfter']:
        result['reason'] = 'changed'
        return result
    if any(path in rows and not row_ok(rows[path]) for path in paths):
        return result
    result.update(decision='observed', reason=None, evidence={'basis': view['basis'], 'epoch': view['epochBefore'], 'freshness': 'not-established'}, cursors={origin: dict(cursor) for origin, cursor in cursors.items()}, rows=[{'path': path, 'status': 'present', 'entry': dict(rows[path])} if path in rows else {'path': path, 'status': 'missing-in-local-fold'} for path in paths])
    return result
