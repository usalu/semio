"""🔎 Check authenticated head claims against a caller-held journal root."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('cut_prefix',Path(__file__).parent/'cut-prefix.py')
base = importlib.util.module_from_spec(spec); spec.loader.exec_module(base)
sidecar_spec = importlib.util.spec_from_file_location('journal_sidecar',Path(__file__).parent/'journal-sidecar.py')
sidecar = importlib.util.module_from_spec(sidecar_spec); sidecar_spec.loader.exec_module(sidecar)
catchup_spec = importlib.util.spec_from_file_location('checkpoint_catchup',Path(__file__).parent/'checkpoint-catchup-window.py')
catchup_window = importlib.util.module_from_spec(catchup_spec); catchup_spec.loader.exec_module(catchup_window)
SEGMENT = re.compile(r'[0-9]{12}\.jsonl\Z')

def verify(root_fd, document, roster, deadline):
    """🚧 Check raw head and extent; caller authenticates and fences the entire view."""
    if not all(hasattr(os,n) for n in ('O_DIRECTORY','O_NOFOLLOW')) or os.open not in os.supports_dir_fd or os.stat not in os.supports_dir_fd: raise ValueError('anchored access unavailable')
    if type(roster) is not list or not 1 <= len(roster) <= 32 or any(type(x) is not str or base.ORIGIN.fullmatch(x) is None for x in roster) or len(set(roster)) != len(roster): raise ValueError('roster')
    heads = document['heads']
    if type(heads) is not dict or set(heads) != set(roster) or document['origin'] not in heads: raise ValueError('incomplete roster')
    total = 0
    for origin in roster:
        claim = heads[origin]
        if type(claim) is not dict: raise ValueError('claim')
        if claim.get('kind') == 'empty': base.shape(claim,('kind',)); continue
        base.shape(claim,('kind','sha256','segmentSha256','segment','bytes','events','hlc'))
        if claim['kind'] != 'head': raise ValueError('kind')
        base.digest(claim['sha256']); base.digest(claim['segmentSha256']); base.integer(claim['segment'],0,999999999999); base.integer(claim['bytes'],1,base.LIMIT); base.integer(claim['events'],1,base.LIMIT)
        if type(claim['hlc']) is not str or base.HLC.fullmatch(claim['hlc']) is None or claim['hlc'][21:] != origin: raise ValueError('hlc')
        total += claim['bytes']
        if total > 64*1024*1024: raise ValueError('aggregate segment limit')
    companion_rows = document.get('companions',[])
    if type(companion_rows) is not list or len(companion_rows) > 128 or ('companions' in document and not companion_rows): raise ValueError('companion count')
    companion_claims = {origin:{} for origin in roster}
    companion_bytes = 0
    for row in companion_rows:
        base.shape(row,('origin','segment','bytes','sha256','disposition'))
        origin,segment = row['origin'],row['segment']
        if type(origin) is not str or origin not in companion_claims or type(segment) is not str or SEGMENT.fullmatch(segment) is None or row['disposition'] != 'preserve': raise ValueError('companion name or disposition')
        claim = heads[origin]
        if claim['kind'] != 'head' or int(segment[:12]) > claim['segment']: raise ValueError('companion parent extent')
        name = '._'+segment
        if name in companion_claims[origin]: raise ValueError('duplicate companion')
        base.integer(row['bytes'],26,65536); base.digest(row['sha256'])
        companion_bytes += row['bytes']
        if companion_bytes > 4*1024*1024: raise ValueError('companion byte limit')
        companion_claims[origin][name] = row
    windows = None
    if 'catchup' in document:
        catchup = document['catchup']
        base.shape(catchup,('baseSha256','origins')); base.digest(catchup['baseSha256'])
        windows = catchup['origins']
        if type(windows) is not dict or set(windows) != set(roster): raise ValueError('catch-up roster')
        count = size = 0
        for origin,window in windows.items():
            base.shape(window,('start','earlier')); base.shape(window['start'],('segment','bytes'))
            start,earlier = window['start'],window['earlier']
            base.integer(start['segment'],0,999999999999); base.integer(start['bytes'],0,base.LIMIT)
            if type(earlier) is not list: raise ValueError('earlier segment rows')
            count += len(earlier)
            if count > 128: raise ValueError('catch-up segment limit')
            if heads[origin]['kind'] == 'empty' and (start['segment'] != 0 or start['bytes'] != 0 or earlier): raise ValueError('empty origin catch-up residue')
            for row in earlier:
                base.shape(row,('segment','bytes','sha256')); base.integer(row['bytes'],1,base.LIMIT); size += row['bytes']
                if size > 64*1024*1024: raise ValueError('catch-up byte limit')
    root_before = base.ident(os.fstat(root_fd))
    if not stat.S_ISDIR(root_before[2]): raise ValueError('directory root required')
    dirs = []; files = []; empty_checks = []; listings = []
    verified_companions = 0
    def tick():
        if time.monotonic() > deadline: raise TimeoutError('deadline')
    def directory(parent,name,optional=False):
        tick()
        try: fd = os.open(name,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=parent)
        except FileNotFoundError:
            if optional: return None
            raise
        dirs.append((fd,parent,name,base.ident(os.fstat(fd)))); return fd
    def absent(parent,name):
        try: os.stat(name,dir_fd=parent,follow_symlinks=False)
        except FileNotFoundError: return True
        return False
    def file(parent,name,maximum):
        tick(); fd = os.open(name,os.O_RDONLY|os.O_NOFOLLOW|getattr(os,'O_NONBLOCK',0),dir_fd=parent)
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_size > maximum: os.close(fd); raise ValueError('file type or size')
        files.append((fd,parent,name,base.ident(info))); return fd,info.st_size
    def listing(fd,maximum):
        names = set()
        with os.scandir(fd) as entries:
            for entry in entries:
                tick(); names.add(entry.name)
                if len(names) > maximum: raise ValueError('listing bound')
        return names
    try:
        v1 = directory(root_fd,'v1'); origins = directory(v1,'origins'); flat = directory(v1,'heads',True)
        flat_names = set() if flat is None else listing(flat,2048)
        if flat is None: empty_checks.append((v1,'heads'))
        else: listings.append((flat,flat_names,2048))
        for origin in roster:
            claim = heads[origin]; od = directory(origins,origin)
            if type(claim) is not dict: raise ValueError('claim')
            if claim.get('kind') == 'empty':
                base.shape(claim,('kind',))
                if not absent(od,'head.json') or any(name.startswith(origin+'_') for name in flat_names): raise ValueError('empty head residue')
                empty_checks.append((od,'head.json'))
                sd = directory(od,'segments',True)
                if sd is None: empty_checks.append((od,'segments'))
                else:
                    names = listing(sd,128)
                    if names: raise ValueError('empty segment residue')
                    listings.append((sd,names,128))
                continue
            fd,size = file(od,'head.json',4096); raw = os.read(fd,4097)
            if len(raw) != size or hashlib.sha256(raw).hexdigest() != claim['sha256']: raise ValueError('head digest')
            actual = json.loads(raw,object_pairs_hook=base.unique)
            wanted = {'version':1,**{key:claim[key] for key in ('segment','bytes','events','hlc')}}
            base.shape(actual,wanted.keys())
            if any(type(actual[k]) is not type(v) or actual[k] != v for k,v in wanted.items()): raise ValueError('head mismatch')
            sd = directory(od,'segments'); names = listing(sd,256); last = f"{claim['segment']:012}.jsonl"
            companions = companion_claims[origin]
            canonical = names - companions.keys()
            if len(canonical) > 128 or last not in canonical or any(SEGMENT.fullmatch(n) is None or int(n[:12]) > claim['segment'] for n in canonical): raise ValueError('segment residue')
            for name,row in companions.items():
                if name not in names or row['segment'] not in canonical: raise ValueError('missing companion or segment')
                paired,_ = file(sd,row['segment'],base.LIMIT)
                companion,size = file(sd,name,65536)
                canonical_info,companion_info = os.fstat(paired),os.fstat(companion)
                if (canonical_info.st_dev,canonical_info.st_ino) == (companion_info.st_dev,companion_info.st_ino) or size != row['bytes']: raise ValueError('companion identity or size')
                data = bytearray()
                while len(data) < size:
                    tick(); chunk = os.read(companion,min(16384,size-len(data)))
                    if not chunk: raise ValueError('short companion read')
                    data.extend(chunk)
                if hashlib.sha256(data).hexdigest() != row['sha256']: raise ValueError('companion digest')
                sidecar.appledouble(data)
                verified_companions += 1
            listings.append((sd,names,256))
            if windows is not None:
                window = windows[origin]
                def open_segment(number):
                    name = f"{number:012}.jsonl"
                    if name not in canonical: raise ValueError('missing catch-up segment')
                    return file(sd,name,base.LIMIT)
                if catchup_window.verify(window['start'],claim,window['earlier'],open_segment,tick) is not True: raise ValueError('catch-up evidence')
                continue
            fd,size = file(sd,last,base.LIMIT)
            if size != claim['bytes']: raise ValueError('short or retained tail')
            remaining = size; lines = 0; last_byte = b''; line_size = 0; digest = hashlib.sha256()
            while remaining:
                tick(); data = os.read(fd,min(65536,remaining))
                if not data: raise ValueError('short read')
                remaining -= len(data); digest.update(data); lines += data.count(b'\n'); last_byte = data[-1:]; parts = data.split(b'\n')
                for part in parts[:-1]:
                    line_size += len(part)+1
                    if line_size > 65536: raise ValueError('line limit')
                    line_size = 0
                line_size += len(parts[-1])
                if line_size > 65536: raise ValueError('line limit')
            if last_byte != b'\n' or lines != claim['events'] or digest.hexdigest() != claim['segmentSha256']: raise ValueError('misaligned, event count or segment digest')
        for fd,parent,name,before in files:
            tick()
            if base.ident(os.fstat(fd)) != before or base.ident(os.stat(name,dir_fd=parent,follow_symlinks=False)) != before: raise ValueError('file changed')
        for fd,names,maximum in listings:
            if listing(fd,maximum) != names: raise ValueError('listing changed')
        for parent,name in empty_checks:
            if not absent(parent,name): raise ValueError('absence changed')
        for fd,parent,name,before in dirs:
            tick()
            if base.ident(os.fstat(fd)) != before or base.ident(os.stat(name,dir_fd=parent,follow_symlinks=False)) != before: raise ValueError('directory changed')
        if base.ident(os.fstat(root_fd)) != root_before: raise ValueError('root changed')
        return {'version':1,'verified':True,'origins':len(roster),'companions':verified_companions,'catchup':windows is not None}
    finally:
        for fd,_,_,_ in files: os.close(fd)
        for fd,_,_,_ in reversed(dirs): os.close(fd)
