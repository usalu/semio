#!/usr/bin/env python3
"""🕳️ missing-mounts.py without its false hits: resolves extensionless targets and escaped paths, TypeScript only: site-gaps.py <folder>…"""
import os, re, subprocess, sys
os.chdir('/Users/ueli/Documents/semio')
out = subprocess.run(['python3', os.path.dirname(os.path.abspath(__file__)) + '/missing-mounts.py', *sys.argv[1:]], capture_output=True, text=True).stdout
for line in out.splitlines():
    if '\t→\t' not in line: continue
    source, target = line.split('\t→\t')
    if not source.endswith(('.ts', '.tsx')): continue
    if '\\u' in target: target = target.encode().decode('unicode_escape').encode('utf-16', 'surrogatepass').decode('utf-16')
    full = os.path.normpath(os.path.join(os.path.dirname(source), target.split('?')[0]))
    if not any(os.path.isfile(full + e) for e in ('', '.ts', '.tsx', '.js', '.json', '/index.ts')): print(full, source, sep='\t')
