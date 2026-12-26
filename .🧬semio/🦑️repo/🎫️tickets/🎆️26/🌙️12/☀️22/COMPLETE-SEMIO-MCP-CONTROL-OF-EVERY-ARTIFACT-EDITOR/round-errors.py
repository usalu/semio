#!/usr/bin/env python3
"""🔎️ The compile errors of a carried check, one block each with its location, without warnings: python3 round-errors.py <label>"""
import os, re, sys
base = os.path.dirname(os.path.abspath(__file__)) + f'/🗑️generated/live-tree/carried/{sys.argv[1]}'
full = next((f'{r}/{n}' for r, _, names in os.walk(base) for n in names if n == 'cargo.log'), base + '.log')
text = open(full, encoding='utf8', errors='replace').read()
seen = set()
for block in re.split(r'\n(?=(?:error|warning)(?:\[|:))', re.sub(r'the operation cargo carried ended with status \d+: no test ran: .*?End of the output: ', '\n', text)):
    if block.startswith('error') and block[:300] not in seen: seen.add(block[:300]); print('\n'.join(l[:300] for l in block.splitlines()[:14]), end='\n\n')
