import json
from pathlib import Path


class Fill:
    def __init__(self, fixture):
        self.page = list(fixture['initialPage'])
        self.bytes = list(fixture['candidate'])
        self.quote = fixture['quote']
        self.state = 'idle'
        self.cursor = self.copy = self.work = 0
        self.cancelled = self.failed = False

    def event(self, operation):
        if operation == 'begin-denied':
            assert self.state == 'idle'
        elif operation in ('begin', 'begin-fault'):
            assert self.state == 'idle' and not self.cancelled
            assert len(self.bytes) <= self.quote['copyBytes']
            self.failed = operation == 'begin-fault'
            self.state = 'pending'
        elif operation == 'settle-pending':
            assert self.state == 'pending'
        elif operation == 'settle-ok':
            assert self.state == 'pending'
            self.copy += len(self.bytes)
            self.work += self.quote['work']
            self.state = 'failed' if self.failed else 'cancelled' if self.cancelled else 'ready'
        elif operation == 'cancel':
            assert self.state in ('idle', 'pending', 'ready')
            self.cancelled = True
            if self.state != 'pending':
                self.state = 'cancelled'
        elif operation == 'stale':
            assert self.state == 'ready'
            self.cancelled = True
            self.state = 'cancelled'
        elif operation == 'commit':
            assert self.state == 'ready' and not self.cancelled
            self.page.extend(self.bytes)
            self.cursor += len(self.bytes)
            self.state = 'idle'
        elif operation == 'close':
            assert self.state in ('cancelled', 'failed')
            self.state = 'closed'
        else:
            raise AssertionError(operation)


def must_refuse(action):
    try:
        action()
    except AssertionError:
        return
    raise AssertionError('unsafe transition accepted')


fixture = json.loads(Path(__file__).with_name('funded-download-fill.json').read_text())
for case in fixture['cases']:
    fill = Fill(fixture)
    for event in case['events']:
        fill.event(event)
    assert (fill.state, fill.page, fill.cursor, fill.copy, fill.work) == (case['state'], case['page'], case['cursor'], case['paidCopy'], case['paidWork']), case['name']
pending = Fill(fixture)
pending.event('begin')
for forbidden in ('begin', 'begin-fault', 'commit', 'close'):
    must_refuse(lambda: pending.event(forbidden))
pending.event('cancel')
must_refuse(lambda: pending.event('commit'))
pending.event('settle-ok')
must_refuse(lambda: pending.event('settle-ok'))
pending.event('close')
must_refuse(lambda: pending.event('begin'))
print('funded fill reference transitions passed')
