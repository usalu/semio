import json
import pathlib
import stat

rows = json.loads(pathlib.Path(__file__).with_name('🔣️anchor-cases.json').read_text())
for row in rows:
    original = row['expected'].split(':')
    current = row['actual'].split(':')
    try:
        sealed = (len(original) == len(current) == 3 and original[:2] == current[:2]
                  and int(current[2]) == int(original[2]) & ~(stat.S_IWUSR | stat.S_IWGRP | stat.S_IWOTH))
    except ValueError:
        sealed = False
    accepted = row['expected'] == row['actual'] or (row['root'] and sealed)
    assert accepted == row['accepted'], row
print(f'Python stat oracle checked {len(rows)} anchor cases')
