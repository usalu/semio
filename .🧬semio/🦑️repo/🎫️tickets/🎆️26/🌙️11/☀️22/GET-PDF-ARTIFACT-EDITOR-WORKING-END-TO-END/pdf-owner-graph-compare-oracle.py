import json, sys

def freeze(value):
    if isinstance(value, dict): return ('object', tuple((key, freeze(value[key])) for key in sorted(value)))
    if isinstance(value, list): return ('array', tuple(map(freeze, value)))
    return (type(value).__name__, value)

rows = json.load(sys.stdin)
print(json.dumps([freeze(row['before']) == freeze(row['after']) for row in rows]))
