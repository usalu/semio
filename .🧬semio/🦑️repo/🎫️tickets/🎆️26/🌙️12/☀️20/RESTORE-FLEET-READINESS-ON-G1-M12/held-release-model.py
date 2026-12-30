"""🛡️ Pure, conservative model of durable held-inbound release eligibility."""

import json
from pathlib import Path
import sys

NEEDED = ('latch', 'pointerDurable', 'receiptDurable', 'receiptValidated', 'epochMatches', 'witnessMatches', 'cutCurrent', 'ownOriginCovered', 'quorumComplete', 'preservedMarker')


def decision(row):
    """🔒 Return eligibility only when every independently verified prerequisite is true."""
    return 'eligible' if all(row.get(key) is True for key in NEEDED) else 'hold'


def trace(steps):
    """🔁 Model persisted pointer and receipt, volatile verification and failure observations."""
    state = {key: True for key in NEEDED}
    state.update(pointerDurable=False, receiptDurable=False, receiptValidated=False)
    for step in steps:
        if step == 'pointer': state['pointerDurable'] = True
        elif step == 'receipt': state['receiptDurable'] = state['pointerDurable']
        elif step == 'verify': state['receiptValidated'] = state['receiptDurable']
        elif step == 'crash': state['receiptValidated'] = False
        elif step == 'winner-advanced': state['cutCurrent'] = False
        elif step == 'stale-epoch': state['epochMatches'] = False
        elif step == 'own-missing': state['ownOriginCovered'] = False
        elif step == 'quorum-lost': state['quorumComplete'] = False
        else: raise ValueError('unknown transition')
    return decision(state)


def main(path):
    """🧪 Run language-neutral synthetic cases, without writing any state."""
    fixture = json.loads(Path(path).read_text())
    cases = fixture['cases']
    for row in cases:
        if decision(row) != row['expected']: raise AssertionError(row['name'])
    if decision({}) != 'hold': raise AssertionError('missing evidence')
    for row in fixture['traces']:
        if trace(row['steps']) != row['expected']: raise AssertionError(row['name'])
    print(f'{len(cases)} held release cases and {len(fixture["traces"])} traces passed; missing evidence remains held')


if __name__ == '__main__': main(sys.argv[1])
