"""📈️ Where new bytes were written: sums the allocated bytes of files born or changed since <minutes>, by the first folders below each root. Reads only; a file cloned from another counts in full, so a sum is an upper bound. usage: disk-growth.py <minutes> <depth> <seconds> <root>..."""
import collections, os, sys, time
minutes, depth, limit = map(int, sys.argv[1:4]); since = time.time() - minutes * 60
for root in sys.argv[4:]:
    began = time.time(); new = collections.Counter(); many = collections.Counter(); seen = set(); files = 0; cut = ""; stack = [(root, 0, "")]
    while stack:
        path, level, key = stack.pop()
        if time.time() - began > limit: cut = " CUT SHORT"; break
        try: entries = list(os.scandir(path))
        except OSError: continue
        for entry in entries:
            try: info = entry.stat(follow_symlinks=False)
            except OSError: continue
            name = (key + "/" + entry.name) if level < depth else key
            if entry.is_dir(follow_symlinks=False): stack.append((entry.path, level + 1, name)); continue
            files += 1
            if max(info.st_mtime, info.st_birthtime) >= since and (info.st_nlink == 1 or info.st_ino not in seen): seen.add(info.st_ino); new[name] += info.st_blocks * 512; many[name] += 1
    print(f"== {root}: {sum(new.values()) / 2**30:.2f} GiB in {sum(many.values())} files of {files}, {time.time() - began:.0f} s{cut}", flush=True)
    for name, size in new.most_common(7):
        if size > 50 << 20: print(f"   {size / 2**30:.2f} GiB {many[name]} files {name[-130:]}", flush=True)
