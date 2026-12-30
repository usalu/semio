"""🪡 Merges live's newer text into a stage, three ways; writes the file and its new base only when no line conflicts."""
import hashlib, json, os, shutil, subprocess, sys
live, folder = '/Users/ueli/Documents/semio', os.path.abspath(sys.argv[1])
record = os.path.join(folder, 'stage.json'); stage = json.load(open(record)); clean = True
digest = lambda path: hashlib.sha256(open(path, 'rb').read()).hexdigest()
for path, base in stage['bases'].items():
    target, own = os.path.join(live, path), os.path.join(folder, 'tree', path)
    if base is None or not os.path.exists(target) or digest(target) == base: continue
    kept = os.path.join(folder, 'base', base)
    if not os.path.exists(kept): print('NO BASE TEXT', path); clean = False; continue
    merged = subprocess.run(['diff3', '-m', own, kept, target], capture_output=True)
    if merged.returncode: print('CONFLICT', path, merged.stdout.decode().count('<<<<<<<')); clean = False; continue
    now = digest(target); shutil.copyfile(target, os.path.join(folder, 'base', now))
    open(own, 'wb').write(merged.stdout); stage['bases'][path] = now; print('merged', path)
json.dump(stage, open(record, 'w'), ensure_ascii=False, indent=2)
sys.exit(0 if clean else 1)
