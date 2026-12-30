"""🧪 Exercise anchored candidate capture using scratch data only."""
import os
from pathlib import Path
import runpy
import tempfile
import time

ticket = Path(__file__).parent
candidate = runpy.run_path(str(ticket/'held-other-delete-custody.py'))
reader = runpy.run_path(str(ticket/'working-preimage.py'))
custody = runpy.run_path(str(ticket/'queue-overlap-working-custody.py'))
scratch = ticket/'🗑️generated'
with tempfile.TemporaryDirectory(dir=scratch) as name:
    base = Path(name); source = base/'source'; destination = base/'vault'
    source.mkdir(); destination.mkdir(); (source/'safe').mkdir()
    (source/'safe/file').write_bytes(b'example')
    (source/'safe/link').symlink_to('file')
    (source/'escape').symlink_to('safe')
    root = os.open(source,os.O_RDONLY|os.O_DIRECTORY); out = os.open(destination,os.O_RDONLY|os.O_DIRECTORY)
    try:
        def capture(path,blob,limit=100):
            return candidate['capture_one'](root,out,path,blob,limit,time.monotonic()+10,reader,custody)
        result = capture('safe/file','one')
        assert result['status']=='preserved' and (destination/'one').read_bytes()==b'example'
        assert capture('safe/link','two')['status']=='link-deferred'
        assert capture('safe/missing','three')['status']=='sampled-absent'
        assert capture('safe/file','four',1)['status']=='batch-limit'
        try: capture('escape/file','five')
        except (OSError,ValueError): pass
        else: raise AssertionError('symlink parent admitted')
        assert candidate['protected']('A/B',{'a/b/c'}) and candidate['protected']('A/B/C',{'a/b'})
        assert not candidate['protected']('a/bb',{'a/b'})
        assert (source/'safe/file').read_bytes()==b'example'
        assert set(p.name for p in destination.iterdir())=={'one'}
    finally: os.close(root); os.close(out)
print('scratch custody cases passed')
