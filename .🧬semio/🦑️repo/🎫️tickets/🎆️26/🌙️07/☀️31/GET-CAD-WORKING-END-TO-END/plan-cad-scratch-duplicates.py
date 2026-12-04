import importlib.util
import json
from pathlib import Path
import time
import sys

helper = Path(__file__).with_name("reclaim-superseded-native-cad-outputs.py")
spec = importlib.util.spec_from_file_location("reclaim", helper)
reclaim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reclaim)

def find_candidates():
    groups = {}
    for bucket in reclaim.ROOT.iterdir():
        if not bucket.is_dir() or bucket.is_symlink():
            continue
        for holder in bucket.iterdir():
            if not holder.is_dir() or holder.is_symlink():
                continue
            try:
                group, output, info, identity = reclaim.unit(bucket.name, holder.name)
            except (ValueError, KeyError, OSError):
                continue
            groups.setdefault((bucket.name, json.dumps(identity, sort_keys=True)), []).append((holder.name, info))
    for (name, _), versions in groups.items():
        versions.sort(key=lambda row: row[1].st_mtime_ns, reverse=True)
        kept, current = versions[0]
        for prior, info in versions[1:]:
            if (info.st_mtime_ns < current.st_mtime_ns and time.time() - info.st_mtime > 24 * 3600
                    and info.st_blocks * 512 >= 8 * 1024**2):
                yield (name, prior, kept, info.st_blocks * 512)

candidates = sorted(find_candidates(), key=lambda row: row[3], reverse=True)
if len(sys.argv) in (2, 3) and sys.argv[1] == "--apply":
    target = int(sys.argv.pop()) if len(sys.argv) == 3 else 12 * 1024**3
    if not 12 * 1024**3 <= target <= 40 * 1024**3:
        raise SystemExit("Expected a finite scratch target between 12 and 40 GiB")
    reclaim.no_scratch_command()
    reclaim.CANDIDATES = [row[:3] for row in candidates[:160]]
    reclaim.FLOOR = target
    reclaim.main()
elif not sys.argv[1:]:
    print(json.dumps({"candidates": candidates, "allocatedBytes": sum(row[3] for row in candidates)}))
else:
    raise SystemExit("Expected no arguments or --apply")
