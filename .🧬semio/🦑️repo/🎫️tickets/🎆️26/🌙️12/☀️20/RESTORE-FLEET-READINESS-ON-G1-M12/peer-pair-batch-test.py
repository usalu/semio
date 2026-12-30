"""🧪 Exercise blocked real authority and an explicitly synthetic verifier."""

import copy
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('pair', here / 'peer-pair-batch.py')
pair = importlib.util.module_from_spec(spec); spec.loader.exec_module(pair)
raw = (here / '🗑️generated/held-ledger-live-tail-0658.json').read_bytes()
rows = pair.rows_from_receipt(raw)
preimages = {row['path']:row['baseSha256'] for row in rows}
assert pair.propose(rows, preimages, None) is None
class SyntheticAuthority:
    def verify_exact_pair(self, received):
        assert received == rows
        return 'a'*64
proposal = pair.propose(rows, preimages, SyntheticAuthority())
assert proposal['remoteSet'] is None
for altered_rows, altered_preimages in [(rows[:1],preimages), (rows,{**preimages, rows[0]['path']:'0'*64})]:
    try: pair.propose(altered_rows, altered_preimages, SyntheticAuthority())
    except ValueError: pass
    else: raise AssertionError('unsafe scope or preimage accepted')
bad = copy.deepcopy(rows); bad[0]['peerSha256'] = '0'*64
try: pair.propose(bad, preimages, SyntheticAuthority())
except ValueError: pass
else: raise AssertionError('altered peer event accepted')
try: pair.rows_from_receipt(raw+b' ')
except ValueError: pass
else: raise AssertionError('changed receipt accepted')
out = here / '🗑️generated/peer-pair-synthetic-proposal.json'
body = json.dumps(proposal, ensure_ascii=False)
try:
    with out.open('x') as stream: stream.write(body)
except FileExistsError:
    if out.read_text() != body: raise ValueError('existing synthetic output differs')
print('missing authority blocked; synthetic pair and four negative cases passed')
