"""🔗 Independently compare file identities and link counts in the shared native fixture."""
import json, os, stat, sys, tempfile
from pathlib import Path
for row in json.loads(Path(sys.argv[1]).read_bytes()):
    with tempfile.TemporaryDirectory(dir=sys.argv[2]) as d:
        path=Path(d)/'publication'
        if row['case']=='directory': path.mkdir()
        else: path.write_bytes(b'publication')
        if row['case']=='linked': os.link(path,Path(d)/'alias')
        before=path.lstat()
        if row['case']=='replaced':
            path.rename(Path(d)/'previous')
            path.write_bytes(b'publication')
        current=path.lstat()
        remove=stat.S_ISREG(current.st_mode) and current.st_nlink==1 and os.path.samestat(before,current)
        if remove: path.unlink()
        assert remove==row['removed'] and path.exists()!=remove
print('4 physical retirement outcomes agree')
