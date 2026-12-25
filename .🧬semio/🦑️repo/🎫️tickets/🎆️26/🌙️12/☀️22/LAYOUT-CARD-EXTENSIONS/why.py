#!/usr/bin/env python3
"""❓️ Prints the last thrown error of a repo log with its facts: why.py <log>"""
import re, sys
s = open(sys.argv[1], 'rb').read().decode('utf8', 'replace'); hits = [m.start() for m in re.finditer(r'(?:RepoError|^error|Error): ', s, re.M)]
for i in hits[-2:]: print(s[i:i + 900].split('\n      at ')[0]); print('--')
