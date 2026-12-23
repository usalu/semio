#!/usr/bin/env python3
"""🔎️ Prints the saved output of laws matching a text: python3 show-law.py <out file> <text>"""
import re, sys
for block in re.split(r'\n(?=(?:ok|TIMEOUT|FAILED -?\d+) \S)', open(sys.argv[1], encoding='utf8').read()):
    if sys.argv[2] in block.split('\n')[0]: print(block[:9000])
