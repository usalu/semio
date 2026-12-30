"""🧭 Lists, per stage, the files whose live text is no longer the text the stage was based on."""
import hashlib, json, os, sys
live, stages = '/Users/ueli/Documents/semio', os.path.expanduser('~/.local/share/semio')
for name in sys.argv[1:]:
    folder = os.path.join(stages, name)
    try: stage = json.load(open(os.path.join(folder, 'stage.json')))
    except OSError as error: print(name, 'unreadable', error); continue
    print('==', name, 'files', len(stage['bases']), 'after', stage.get('after'))
    for path, base in stage['bases'].items():
        target, own = os.path.join(live, path), os.path.join(folder, 'tree', path)
        now = hashlib.sha256(open(target, 'rb').read()).hexdigest() if os.path.exists(target) else None
        mine = hashlib.sha256(open(own, 'rb').read()).hexdigest() if os.path.exists(own) else None
        value = base if isinstance(base, (str, type(None))) else base.get('sha256', base)
        state = 'landed' if mine == now else 'current' if value == now or (value and now and now.startswith(str(value))) else 'MOVED'
        if state != 'current': print('  ', state, path, str(value)[:12], str(now)[:12])
