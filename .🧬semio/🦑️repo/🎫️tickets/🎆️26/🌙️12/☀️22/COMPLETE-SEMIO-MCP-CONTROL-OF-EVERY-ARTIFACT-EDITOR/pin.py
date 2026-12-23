"""📌 Pins paths of the frozen copy: python3 pin.py then|live <path> …; `then` = the version of 14:55, `live` = the live file. Writes overlay-by-hand and the copy."""
import hashlib, json, os, subprocess, sys
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); a = json.load(open(T + '/🗑️generated/shared/as-of.json')); f = T + '/overlay-by-hand/paths.json'; hand = json.load(open(f))
for p in sys.argv[2:]:
    if sys.argv[1] == 'live': data = open(p, 'rb').read()
    else:
        h = a[p]['then'] or a[p]['base']
        data = open(f'/Volumes/semio-store/v1/blobs/{h[:2]}/{h}', 'rb').read() if h else subprocess.run(['git', 'show', f'f7277870b18d:{p}'], capture_output=True, check=True).stdout
    k = hashlib.sha1(p.encode()).hexdigest(); hand[p] = k; open(f'{T}/overlay-by-hand/{k}', 'wb').write(data)
    q = '.cache/native-mcp/src/' + p; os.makedirs(os.path.dirname(q), exist_ok=True)
    if os.path.exists(q): os.unlink(q)
    open(q, 'wb').write(data); print(p[-70:], len(data))
json.dump(hand, open(f, 'w', encoding='utf8'), ensure_ascii=False, indent=1)
