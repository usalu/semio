"""🧬️ Removes the build units that were compiled from another source tree than the one named and whose source files differ there:
clone-units.py <source tree> <build folder> [--check]. Clones of one source share Cargo's unit names, and Cargo looks for changes at the
paths of the tree that compiled a unit, so without this a build from a changed clone answers "fresh" with old code."""
import os, re, shutil, sys, filecmp
source, build = os.path.realpath(sys.argv[1]), sys.argv[2]; check = '--check' in sys.argv
trees = os.path.realpath('.cache/native-mcp') + '/'
origin = re.compile((re.escape(trees) + r'([^/\x00-\x1f]+(?:/2/src)?)/').encode())
same, gone, kept = {}, [], 0
def equal(a, b):
    if (a, b) not in same:
        try: same[a, b] = filecmp.cmp(a, b, shallow=False)
        except OSError: same[a, b] = False
    return same[a, b]
for folder, folders, _ in os.walk(build):
    if os.path.basename(folder) != 'build': continue
    folders[:] = []
    for crate in os.listdir(folder):
        for unit in os.listdir(os.path.join(folder, crate)) if os.path.isdir(os.path.join(folder, crate)) else []:
            path = os.path.join(folder, crate, unit); prints, out = os.path.join(path, 'fingerprint'), os.path.join(path, 'out')
            if not os.path.isdir(prints): continue
            found = {m.decode('utf8', 'replace') for n in os.listdir(prints) if n.startswith('dep-') for m in origin.findall(open(os.path.join(prints, n), 'rb').read())}
            found = {t for t in found if os.path.isdir(trees + t + '/🧰️framework') and os.path.realpath(trees + t) != source}
            if not found: continue
            files = set()
            for n in os.listdir(out) if os.path.isdir(out) else []:
                if n.endswith('.d'):
                    for line in open(os.path.join(out, n), encoding='utf8', errors='replace'):
                        if ': ' in line: files |= {f.replace('\0', ' ') for f in line.split(': ', 1)[1].replace('\\ ', '\0').split()}
            files = {f for f in files if not os.path.isabs(f)}
            if any(not equal(f'{trees}{t}/{f}', f'{source}/{f}') for t in found for f in files):
                gone.append(f'{crate}/{unit}')
                if not check: shutil.rmtree(path)
            else: kept += 1
print(f'clone-units: {len(gone)} units of other trees with other sources {"found" if check else "removed"}, {kept} equal ones kept: {", ".join(sorted({g.split("/")[0] for g in gone})[:12])}')
