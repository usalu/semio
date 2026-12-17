import json
import runpy
from pathlib import Path

folder = Path(__file__).resolve().parent
root = folder.parents[6]
fixture = json.loads((folder / 'heavy-headroom.json').read_text(encoding='utf-8'))
policy = json.loads((root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json').read_text(encoding='utf-8'))['hostCapacity']
memory = policy['memory']
ladder = runpy.run_path(str(root / '🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧗️ladder/🐍️.py'))
floor, cap = ladder['bookable'](fixture['totalMegabytes'])
room = min(fixture['availableMegabytes'] - floor, cap * memory['budgetBasisPoints'] // 10000)
first, second = fixture['requests']
whole = first['fixedMegabytes'] + first['preferredJobs'] * first['perJobMegabytes']
minimum = first['fixedMegabytes'] + first['minimumJobs'] * first['perJobMegabytes']
assert ladder['heavy'](cap, {'request': {'fixed': first['fixedMegabytes'], 'perJob': first['perJobMegabytes'], 'preferredJobs': first['preferredJobs'], 'priority': first['priority'], 'operation': first['operation']}})
assert minimum <= room < whole and second['fixedMegabytes'] <= room < minimum + second['fixedMegabytes']
expected = {'installer': {'verdict': 'wait', 'jobs': 0, 'reservedMegabytes': 0}, 'small': {'verdict': 'admit', 'jobs': 1, 'reservedMegabytes': second['fixedMegabytes']}}
assert expected == fixture['expected']
print(json.dumps(expected, sort_keys=True))
