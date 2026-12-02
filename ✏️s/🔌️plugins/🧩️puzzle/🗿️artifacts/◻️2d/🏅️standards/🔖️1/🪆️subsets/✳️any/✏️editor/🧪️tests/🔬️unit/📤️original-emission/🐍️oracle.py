import json
from pathlib import Path

case = json.loads(Path(__file__).with_name('🔣️.json').read_text(encoding='utf-8'))
nodes = set()
counts = [len(nodes)]
nodes.add(case['nodeId'])
counts.append(len(nodes))
nodes.remove(case['nodeId'])
counts.append(len(nodes))
nodes.add(case['nodeId'])
counts.append(len(nodes))
assert counts == case['visibleCounts']
