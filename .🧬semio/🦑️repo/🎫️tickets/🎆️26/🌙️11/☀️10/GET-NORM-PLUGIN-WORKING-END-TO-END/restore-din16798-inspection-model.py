from pathlib import Path
import difflib, io, json, tarfile

archive=tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
names=[m.name for m in archive.getmembers() if 'din16798' in m.name and any(m.name.endswith('🧬️schema/📸️snapshot/'+n) for n in ('🦀️.rs','🟦️.ts','🔣️.json'))]
assert len(names)==3
paths=[Path(n) for n in names];before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths}
changes={}
for path in paths:
    old=archive.extractfile(str(path)).read().decode();s=before[path].decode()
    if path.suffix=='.json':
        a=json.loads(s)['$defs']['VentilationInspectionEvidence'];b=json.loads(old)['$defs']['VentilationInspectionEvidence']
        assert len(b['properties'])-len(a['properties'])==97
        assert all(b['properties'].get(k)==v for k,v in a['properties'].items())
        assert {k:v for k,v in a.items() if k!='properties'}=={k:v for k,v in b.items() if k!='properties'}
        marker='"VentilationInspectionEvidence": '
        assert s.count(marker)==old.count(marker)==1
        def span(text):
            start=text.index(marker)+len(marker);_,size=json.JSONDecoder().raw_decode(text[start:]);return start,start+size
        start,end=span(s);i,j=span(old);s=s[:start]+old[i:j]+s[end:]
    elif path.suffix=='.rs':
        a=s.splitlines(keepends=True);b=old.splitlines(keepends=True);edits=[]
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            if op=='insert' and 'pub distribution_state:' in ''.join(b[k:l]): edits.append((i,''.join(b[k:l])))
        assert len(edits)==1
        i,fragment=edits[0];a.insert(i,fragment);s=''.join(a)
    else:
        a=s.splitlines(keepends=True);b=old.splitlines(keepends=True);edits=[]
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            block=''.join(b[k:l])
            if op=='insert' and 'distributionState:' in block: edits.append((i,j,block))
            if op=='replace' and block.startswith('export const parseDin16798VentilationInspectionEvidence:'): edits.append((i,j,block))
        assert len(edits)==2
        for i,j,fragment in reversed(edits):a[i:j]=[fragment]
        s=''.join(a)
    changes[path]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-inspection-model-pre-recovery-20261213T2114Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered 97 inspection fields in snapshot model',backup)
