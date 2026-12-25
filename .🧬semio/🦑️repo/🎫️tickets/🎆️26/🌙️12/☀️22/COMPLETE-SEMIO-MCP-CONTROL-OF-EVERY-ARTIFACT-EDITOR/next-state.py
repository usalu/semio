#!/usr/bin/env python3
"""🚥️ Writes the line at the top of report-live-tree.md that says whether .cache/native-mcp/live-next may be written: python3 next-state.py "in use: …" | "free: …". While next-fixes/keep exists the tree stays in use between rounds. A second argument is a condition: the line changes only while it contains that text, so the end of a round never clears the mark of someone else. While a copy runs only the fleet session, the freeze or a call that names the line changes it; a frozen line changes only with the condition "frozen". The words "in use: … copies" and "frozen" close the tree for next-may-write.py."""
import os, re, sys, time
T = os.path.dirname(os.path.abspath(__file__)); f = T + '/report-live-tree.md'; text = open(f, encoding='utf8').read(); state = sys.argv[1]
if state.startswith('free') and os.path.exists(T + '/next-fixes/keep'): state = 'in use: ' + open(T + '/next-fixes/keep', encoding='utf8').read().strip()
first = text.split('\n', 1)[0]; named = len(sys.argv) > 2 and sys.argv[2]
if named and named not in first: sys.exit()
if 'live-next: frozen' in first and named != 'frozen': print('frozen, line kept'); sys.exit()
if re.search(r'live-next: in use: [^*]*\bcop(y|ies|ying)\b', first) and not named and 'fleet session' not in state and not state.startswith('frozen'): sys.exit('line kept, a copy is running: ' + first)
line = f'**live-next: {state}** ({time.strftime("%d %B %H:%M")})\n\n'; text = re.sub(r'\A\*\*live-next: .*\n\n', '', text)
open(f + '.new', 'w', encoding='utf8').write(line + text); os.replace(f + '.new', f)
