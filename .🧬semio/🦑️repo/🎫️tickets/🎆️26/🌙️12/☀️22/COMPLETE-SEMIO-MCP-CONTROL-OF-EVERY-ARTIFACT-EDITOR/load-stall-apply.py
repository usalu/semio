"""🐢️ A document load that keeps completing work is not stopped by a fixed time: the policy's hard wall goes from 300 s to 30 min (the
30 s progress grace already ends a stalled load), with the shared cases saying so. Live and copy; rerunnable."""
import pathlib

root = pathlib.Path(__file__).resolve().parents[7]
folder = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/'
old_row = '{"id":"bounded-sustained-work","callerMilliseconds":null,"polls":[[208000,1,7,"running"],[236000,2,7,"running"],[264000,3,7,"running"],[289000,4,7,"running"]],"readyMilliseconds":301000,"stopMilliseconds":300000,"settleMilliseconds":360000,"success":false},'
new_rows = [
    '{"id":"sustained-work-outlives-any-fixed-time","callerMilliseconds":null,"polls":[[208000,1,7,"running"],[236000,2,7,"running"],[264000,3,7,"running"],[289000,4,7,"running"],[318000,5,7,"running"],[340000,6,7,"running"]],"readyMilliseconds":365000,"stopMilliseconds":370000,"settleMilliseconds":430000,"success":true},',
    '{"id":"stalled-after-progress","callerMilliseconds":null,"polls":[[208000,1,7,"running"],[250000,2,7,"running"]],"readyMilliseconds":260000,"stopMilliseconds":238000,"settleMilliseconds":298000,"success":false},',
]
for base in (root, root / '.cache/native-mcp/src'):
    policy = base / (folder + 'archive-load-budget.json')
    cases = base / (folder + '🧪️tests/load-budgets.json')
    policy.write_text(policy.read_text(encoding='utf-8').replace('"maximumWallMilliseconds": 300000', '"maximumWallMilliseconds": 1800000'), encoding='utf-8')
    text = cases.read_text(encoding='utf-8')
    if old_row in text:
        cases.write_text(text.replace(old_row, '\n  '.join(new_rows)), encoding='utf-8')
    assert 'sustained-work-outlives-any-fixed-time' in cases.read_text(encoding='utf-8') and '1800000' in policy.read_text(encoding='utf-8'), str(base)
    print('applied to', 'copy' if 'native-mcp' in str(base) else 'live')
