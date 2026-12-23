#!/usr/bin/env python3
"""🧷️ Keeps the build copy's files that jobs-port.py changes (listed in <folder>/files) and puts them back:
jobs-copy-backup.py save|restore <folder>."""
import os, shutil, sys
os.chdir('/Users/ueli/Documents/semio/.cache/native-mcp/src')
mode, folder = sys.argv[1], sys.argv[2]
for index, path in enumerate(open(os.path.join(folder, 'files'), encoding='utf8').read().split('\n')):
    if not path:
        continue
    kept = os.path.join(folder, str(index))
    if mode == 'save':
        if os.path.exists(path):
            shutil.copyfile(path, kept)
    elif os.path.exists(kept):
        shutil.copyfile(kept, path)
    elif os.path.exists(path):
        os.remove(path)
